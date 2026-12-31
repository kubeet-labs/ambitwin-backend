use axum::{Json, response::IntoResponse};
use futures::future::join_all;
use log::error;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, Instant};

use crate::infra::claims::GatewayClaims;
use crate::infra::discovery::discover_services;
use telemetry_schema::{MetricContract, MetricsDiscoveryResponse};

/// `GET /`: the metric catalog merged from every `*_METRICS_URL` source.
// claims unused: any signed-in caller sees the same catalog
pub async fn get_metric_catalog(_claims: GatewayClaims) -> impl IntoResponse {
    let metrics = catalog(&KEPT, discover_services(std::env::vars())).await;
    Json(serde_json::json!({ "metrics": metrics })).into_response()
}

// The catalog changes only with a release of a source.
const KEEP_FOR: Duration = Duration::from_secs(60 * 60);
const RETRY_AFTER: Duration = Duration::from_secs(60);

/// The last complete catalog, and when to read it again.
type Kept = Mutex<Option<(Instant, Vec<MetricContract>)>>;

static KEPT: Kept = Mutex::new(None);

async fn catalog(kept: &Kept, service_urls: Vec<String>) -> Vec<MetricContract> {
    let previous = match kept.lock().unwrap().as_mut() {
        Some((next_read, metrics)) if Instant::now() < *next_read => return metrics.clone(),
        Some((next_read, metrics)) => {
            // set before reading: one request waits for the sources, the others get the kept copy
            *next_read = Instant::now() + RETRY_AFTER;
            Some(metrics.clone())
        }
        None => None,
    };
    let (metrics, complete) = collect_metrics(service_urls).await;
    if !complete {
        return previous.unwrap_or(metrics);
    }
    *kept.lock().unwrap() = Some((Instant::now() + KEEP_FOR, metrics.clone()));
    metrics
}

// one pool for every request; a hung source cannot stall the catalog past 2 s
static CLIENT: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(2))
        .build()
        .expect("reqwest client builds")
});

/// One source's `/contracts`, with `source` filled when missing; `None` when it cannot be read.
async fn fetch_service_metrics(service_url: &str) -> Option<Vec<MetricContract>> {
    let url = format!("{service_url}/contracts");
    let answer: reqwest::Result<MetricsDiscoveryResponse> =
        async { CLIENT.get(&url).send().await?.json().await }.await;
    let (metrics, default_source) = match answer {
        Ok(MetricsDiscoveryResponse::ServiceContract(contract)) => {
            (contract.metrics, contract.service)
        }
        Ok(MetricsDiscoveryResponse::Metrics(metrics)) => (metrics, service_url.to_string()),
        Err(error) => {
            error!("cannot read metrics from {url}: {error}");
            return None;
        }
    };
    Some(
        metrics
            .into_iter()
            .map(|mut metric| {
                metric.source.get_or_insert_with(|| default_source.clone());
                metric
            })
            .collect(),
    )
}

/// The merged catalog, and whether every source answered.
async fn collect_metrics(service_urls: Vec<String>) -> (Vec<MetricContract>, bool) {
    let per_service = join_all(service_urls.iter().map(|url| fetch_service_metrics(url))).await;
    let complete = per_service.iter().all(Option::is_some);
    // merged in source order: the first copy of a duplicate wins
    let mut catalog = Vec::new();
    for metric in per_service.into_iter().flatten().flatten() {
        push_unique_metric(&mut catalog, metric);
    }
    (catalog, complete)
}

fn push_unique_metric(possible_metrics: &mut Vec<MetricContract>, metric: MetricContract) {
    if possible_metrics.iter().any(|existing| {
        existing.kind == metric.kind
            && existing.interface == metric.interface
            && existing.source == metric.source
    }) {
        return;
    }

    possible_metrics.push(metric);
}

#[cfg(test)]
mod tests {
    use super::{get_metric_catalog, push_unique_metric};
    use crate::api::testing::claims;
    use axum::body::to_bytes;
    use axum::response::IntoResponse;

    use telemetry_schema::{LimitContract, MetricContract};

    /// The body is always a `metrics` array, even with no source configured.
    #[tokio::test]
    async fn returns_a_metrics_array_even_with_no_services_discovered() {
        let response = get_metric_catalog(claims()).await.into_response();

        assert_eq!(response.status(), axum::http::StatusCode::OK);
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
        assert!(
            body.get("metrics")
                .and_then(|metrics| metrics.as_array())
                .is_some(),
            "expected a metrics array, got {body}"
        );
    }

    fn metric(source: &str) -> MetricContract {
        metric_with("temperature", "ITemperature", source)
    }

    fn metric_with(kind: &str, interface: &str, source: &str) -> MetricContract {
        MetricContract {
            kind: kind.to_string(),
            label: format!("Label {}", kind),
            interface: interface.to_string(),
            unit: None,
            actions: vec![],
            limit: LimitContract::default(),
            aggregation: None,
            source: Some(source.to_string()),
        }
    }

    #[test]
    fn push_unique_metric_ignores_exact_duplicates() {
        let mut possible_metrics = Vec::new();
        let duplicate = metric("telemetry");

        push_unique_metric(&mut possible_metrics, duplicate.clone());
        push_unique_metric(&mut possible_metrics, duplicate);

        assert_eq!(possible_metrics.len(), 1);
    }

    #[test]
    fn push_unique_metric_keeps_same_kind_with_different_interface() {
        let mut metrics = Vec::new();
        push_unique_metric(
            &mut metrics,
            metric_with("temperature", "ITemperatureV1", "svc"),
        );
        push_unique_metric(
            &mut metrics,
            metric_with("temperature", "ITemperatureV2", "svc"),
        );
        assert_eq!(metrics.len(), 2);
    }

    #[test]
    fn push_unique_metric_keeps_same_metric_from_different_services() {
        let mut possible_metrics = Vec::new();

        push_unique_metric(&mut possible_metrics, metric("telemetry"));
        push_unique_metric(&mut possible_metrics, metric("air-service"));

        assert_eq!(possible_metrics.len(), 2);
    }

    use super::collect_metrics;
    use serde_json::json;
    use std::time::Duration;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    /// Mounts a `GET /contracts` response on a fresh mock server and returns it.
    async fn mock_contracts(body: serde_json::Value) -> MockServer {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/contracts"))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .mount(&server)
            .await;
        server
    }

    #[tokio::test]
    async fn collects_bare_array_response_and_backfills_source_from_url() {
        let server = mock_contracts(json!([{
            "kind": "temperature",
            "label": "Temperature",
            "interface": "ITemperature",
            "fields": []
        }]))
        .await;

        let (metrics, _) = collect_metrics(vec![server.uri()]).await;

        assert_eq!(metrics.len(), 1);
        assert_eq!(metrics[0].kind, "temperature");
        assert_eq!(metrics[0].source.as_deref(), Some(server.uri().as_str()));
    }

    #[tokio::test]
    async fn collects_service_contract_response_and_backfills_source_from_service_name() {
        let server = mock_contracts(json!({
            "service": "telemetry",
            "metrics": [{
                "kind": "co2",
                "label": "CO2",
                "interface": "IAirQuality",
                "fields": []
            }]
        }))
        .await;

        let (metrics, _) = collect_metrics(vec![server.uri()]).await;

        assert_eq!(metrics.len(), 1);
        assert_eq!(metrics[0].source.as_deref(), Some("telemetry"));
    }

    #[tokio::test]
    async fn dedupes_identical_metrics_returned_by_one_service() {
        let server = mock_contracts(json!({
            "service": "telemetry",
            "metrics": [
                { "kind": "temperature", "label": "T", "interface": "ITemperature", "fields": [] },
                { "kind": "temperature", "label": "T", "interface": "ITemperature", "fields": [] }
            ]
        }))
        .await;

        let (metrics, _) = collect_metrics(vec![server.uri()]).await;

        assert_eq!(metrics.len(), 1);
    }

    #[tokio::test]
    async fn skips_service_returning_unparseable_body() {
        // nothing mounted: wiremock answers 404 with a body that does not parse
        let server = MockServer::start().await;
        let (metrics, _) = collect_metrics(vec![server.uri()]).await;
        assert!(metrics.is_empty());
    }

    #[tokio::test]
    async fn keeps_reachable_service_when_another_is_unreachable() {
        let server = mock_contracts(json!([{
            "kind": "temperature",
            "label": "Temperature",
            "interface": "ITemperature",
            "fields": []
        }]))
        .await;

        // nothing listens on port 1
        let (metrics, _) =
            collect_metrics(vec!["http://127.0.0.1:1".to_string(), server.uri()]).await;

        assert_eq!(metrics.len(), 1);
        assert_eq!(metrics[0].kind, "temperature");
    }

    #[tokio::test]
    async fn skips_service_that_exceeds_timeout() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/contracts"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_delay(Duration::from_secs(5))
                    .set_body_json(json!([])),
            )
            .mount(&server)
            .await;

        let (metrics, _) = collect_metrics(vec![server.uri()]).await;
        assert!(metrics.is_empty());
    }

    use super::{RETRY_AFTER, catalog};
    use std::sync::Mutex;
    use std::time::Instant;

    #[tokio::test]
    async fn a_complete_catalog_is_read_once_and_kept() {
        let server = mock_contracts(json!([
            { "kind": "co2", "label": "CO2", "interface": "ICo2" }
        ]))
        .await;
        let kept = Mutex::new(None);

        catalog(&kept, vec![server.uri()]).await;
        let second = catalog(&kept, vec![server.uri()]).await;

        assert_eq!(second.len(), 1);
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }

    #[tokio::test]
    async fn a_failed_source_leaves_the_kept_catalog_and_is_retried_soon() {
        let due_now = Instant::now();
        let kept = Mutex::new(Some((due_now, vec![metric("telemetry")])));

        let answer = catalog(&kept, vec!["http://127.0.0.1:1".to_string()]).await;

        assert_eq!(answer, [metric("telemetry")]);
        let (next_read, _) = kept.lock().unwrap().clone().unwrap();
        assert!(next_read > due_now);
        assert!(next_read <= Instant::now() + RETRY_AFTER);
    }

    #[tokio::test]
    async fn an_incomplete_catalog_is_served_but_not_kept() {
        let server = mock_contracts(json!([
            { "kind": "co2", "label": "CO2", "interface": "ICo2" }
        ]))
        .await;
        let kept = Mutex::new(None);

        let sources = vec!["http://127.0.0.1:1".to_string(), server.uri()];
        assert_eq!(catalog(&kept, sources).await.len(), 1);
        assert!(kept.lock().unwrap().is_none());
    }
}
