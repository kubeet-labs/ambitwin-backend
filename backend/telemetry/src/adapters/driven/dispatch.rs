use crate::kernel::ports::{ActionDispatch, DispatchError};
use crate::types::sensor::Command;
use async_trait::async_trait;
use reqwest::Url;
use serde::Deserialize;
use serde_json::{Map, Value};
use sqlx::PgPool;
use std::collections::{HashMap, HashSet};
use std::time::Duration;

// A hung device raises no error, so without a timeout the action request would never answer.
const TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Deserialize)]
pub struct Binding {
    pub path: String,
    #[serde(default = "post")]
    pub method: String,
    #[serde(default)]
    pub fields: HashMap<String, String>,
}

fn post() -> String {
    "POST".to_owned()
}

pub type Bindings = HashMap<String, HashMap<String, Binding>>;

pub struct HttpDispatch {
    sensors_pool: PgPool,
    bindings: Bindings,
    device_origins: HashSet<String>,
    client: reqwest::Client,
}

impl HttpDispatch {
    pub fn new(sensors_pool: PgPool, bindings: Bindings, device_origins: HashSet<String>) -> Self {
        Self {
            sensors_pool,
            bindings,
            device_origins,
            client: reqwest::Client::builder()
                .timeout(TIMEOUT)
                // a listed device must not pass the call on to an unlisted address
                .redirect(reqwest::redirect::Policy::none())
                .build()
                .expect("reqwest client builds"),
        }
    }

    /// `origins` is the comma-separated `DEVICE_ORIGINS`; blank means no device can be commanded.
    pub fn from_json(pool: PgPool, raw: &str, origins: &str) -> anyhow::Result<Self> {
        Ok(Self::new(
            pool,
            serde_json::from_str(raw)?,
            parse_origins(origins)?,
        ))
    }

    pub fn actions_for_sensor(&self, driver: Option<&str>) -> Vec<String> {
        let Some(driver) = driver else {
            return Vec::new();
        };
        let mut names: Vec<String> = self
            .bindings
            .get(driver)
            .map(|actions| actions.keys().cloned().collect())
            .unwrap_or_default();
        names.sort();
        names
    }

    async fn resolve_target(&self, command: &Command) -> Result<(String, Binding), DispatchError> {
        let row: Option<(Option<String>, Option<String>)> = sqlx::query_as(
            "select driver, endpoint from sensors
             where building_id = $1 and sensor_id = $2",
        )
        .bind(&command.building_id)
        .bind(&command.sensor_id)
        .fetch_optional(&self.sensors_pool)
        .await
        .map_err(|error| DispatchError::Unreachable(error.to_string()))?;

        let unconfigured = || {
            DispatchError::Unconfigured(format!(
                "no binding for sensor {} on action {}.",
                command.sensor_id, command.action
            ))
        };

        let (Some(driver), Some(endpoint)) = row.ok_or_else(unconfigured)? else {
            return Err(unconfigured());
        };
        let binding = self
            .bindings
            .get(&driver)
            .and_then(|actions| actions.get(&command.action))
            .ok_or_else(unconfigured)?;

        Ok((endpoint, binding.clone()))
    }
}

fn rename(binding: &Binding, arguments: &Map<String, Value>) -> Map<String, Value> {
    binding
        .fields
        .iter()
        .filter_map(|(ours, theirs)| Some((theirs.clone(), arguments.get(ours).cloned()?)))
        .collect()
}

fn parse_origins(raw: &str) -> anyhow::Result<HashSet<String>> {
    raw.split(',')
        .map(str::trim)
        .filter(|origin| !origin.is_empty())
        .map(|origin| {
            // "host:3000" parses as a URL with scheme "host": it would list nothing, silently
            anyhow::ensure!(
                is_http(origin),
                "DEVICE_ORIGINS: {origin} must start with http:// or https://"
            );
            Ok(Url::parse(origin)?.origin().ascii_serialization())
        })
        .collect()
}

/// The address to call, or `None` when `DEVICE_ORIGINS` does not list the device.
fn device_url(endpoint: &str, path: &str, device_origins: &HashSet<String>) -> Option<Url> {
    let mut url = Url::parse(endpoint).ok()?;
    if !device_origins.contains(&url.origin().ascii_serialization()) {
        return None;
    }
    // a query or fragment in the endpoint would swallow the binding's path
    url.set_query(None);
    url.set_fragment(None);
    let full_path = format!("{}{path}", url.path().trim_end_matches('/'));
    url.set_path(&full_path);
    Some(url)
}

pub(crate) fn is_http(url: &str) -> bool {
    let url = url.to_ascii_lowercase();
    url.starts_with("http://") || url.starts_with("https://")
}

#[async_trait]
impl ActionDispatch for HttpDispatch {
    async fn dispatch(&self, command: &Command) -> Result<(), DispatchError> {
        let (endpoint, binding) = self.resolve_target(command).await?;
        let Some(url) = device_url(&endpoint, &binding.path, &self.device_origins) else {
            log::error!(
                "refusing endpoint outside DEVICE_ORIGINS for sensor {}",
                command.sensor_id
            );
            return Err(DispatchError::Unconfigured(
                "action configuration is unavailable.".to_owned(),
            ));
        };

        let method = reqwest::Method::from_bytes(binding.method.as_bytes())
            .map_err(|_| DispatchError::Unconfigured("unsupported method.".to_owned()))?;

        let response = self
            .client
            .request(method, url)
            .json(&Value::Object(rename(&binding, &command.arguments)))
            .send()
            .await
            .map_err(|error| DispatchError::Unreachable(error.to_string()))?;

        if !response.status().is_success() {
            return Err(DispatchError::Status(response.status().as_u16()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn bindings() -> Bindings {
        serde_json::from_str(
            r#"{ "tp-simulator": {
                   "setTarget": { "path": "/control/receive", "fields": { "target": "value" } },
                   "increase":  { "path": "/control/step", "method": "PUT", "fields": {} } } }"#,
        )
        .unwrap()
    }

    fn arguments(value: Value) -> Map<String, Value> {
        value.as_object().cloned().unwrap()
    }

    #[test]
    fn our_parameter_names_are_renamed_to_the_devices() {
        let binding = bindings()["tp-simulator"]["setTarget"].clone();
        let body = rename(&binding, &arguments(serde_json::json!({ "target": 21 })));
        assert_eq!(body["value"], 21);
        assert!(!body.contains_key("target"));
    }

    #[test]
    fn an_argument_the_binding_does_not_map_is_dropped() {
        let binding = bindings()["tp-simulator"]["setTarget"].clone();
        let body = rename(
            &binding,
            &arguments(serde_json::json!({ "target": 21, "unit": "C" })),
        );
        assert_eq!(body.len(), 1);
    }

    #[test]
    fn an_action_without_fields_sends_an_empty_body() {
        let binding = bindings()["tp-simulator"]["increase"].clone();
        assert!(rename(&binding, &arguments(serde_json::json!({ "step": 2 }))).is_empty());
    }

    #[test]
    fn method_defaults_to_post() {
        assert_eq!(bindings()["tp-simulator"]["setTarget"].method, "POST");
        assert_eq!(bindings()["tp-simulator"]["increase"].method, "PUT");
    }

    #[test]
    fn every_action_of_a_driver_has_its_own_method_and_path() {
        let shipped: Bindings =
            serde_json::from_str(include_str!("../../../bindings.json")).unwrap();
        for (driver, actions) in shipped {
            let requests: HashSet<_> = actions.values().map(|b| (&b.method, &b.path)).collect();
            assert_eq!(requests.len(), actions.len(), "{driver}");
        }
    }

    #[test]
    fn only_a_listed_origin_is_called_and_always_on_the_bindings_path() {
        let listed = HashSet::from(["http://device:3000".to_owned()]);
        let called = |endpoint: &str| {
            device_url(endpoint, "/control/receive", &listed).map(|url| url.to_string())
        };
        let expected = Some("http://device:3000/control/receive".to_owned());
        assert_eq!(called("http://device:3000"), expected);
        assert_eq!(called("HTTP://Device:3000/?x=#y"), expected);
        for refused in [
            "http://registry:3000/#",
            "http://device:9000",
            "https://device:3000",
            "http://device:3000@registry:3000",
            "http://169.254.169.254",
            "file:///etc/passwd",
            "not a url",
        ] {
            assert_eq!(called(refused), None, "{refused}");
        }
    }

    #[test]
    fn an_origin_without_http_stops_the_start() {
        assert!(parse_origins("sensor-simulator:3000").is_err());
        assert!(parse_origins("").unwrap().is_empty());
        assert_eq!(parse_origins("http://a:1, https://b/x").unwrap().len(), 2);
    }

    #[test]
    fn only_http_urls_are_accepted() {
        assert!(is_http("http://a/b"));
        assert!(is_http("HTTPS://a/b"));
        assert!(!is_http("file:///etc/passwd"));
        assert!(!is_http("unix:///var/run/docker.sock"));
    }
}
