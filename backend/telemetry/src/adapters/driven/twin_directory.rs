use crate::kernel::ports::BuildingDirectory;
use async_trait::async_trait;
use dashmap::DashMap;
use std::time::{Duration, Instant};

const TTL: Duration = Duration::from_secs(60);
const MAX_ENTRIES: usize = 10_000;
// A hung twin raises no error, so without a timeout every gated read would hang with it.
const TIMEOUT: Duration = Duration::from_secs(5);

/// Building id and the caller's claims: digital-twin answers only with the caller's own domains.
type Key = (String, String);

pub struct TwinDirectory {
    base_url: String,
    client: reqwest::Client,
    cache: DashMap<Key, (Instant, Vec<String>)>,
}

impl TwinDirectory {
    pub fn new(base_url: String) -> Self {
        Self::with_timeout(base_url, TIMEOUT)
    }

    pub fn with_timeout(base_url: String, timeout: Duration) -> Self {
        Self {
            base_url,
            client: reqwest::Client::builder()
                .timeout(timeout)
                .build()
                .expect("reqwest client builds"),
            cache: DashMap::new(),
        }
    }

    fn cached(&self, key: &Key) -> Option<Vec<String>> {
        let entry = self.cache.get(key)?;
        let (stored_at, domains) = entry.value();
        (stored_at.elapsed() < TTL).then(|| domains.clone())
    }

    /// Past `MAX_ENTRIES`, new answers go uncached: a lookup costs less than unbounded memory.
    fn remember(&self, key: Key, domains: Vec<String>) {
        if self.cache.len() >= MAX_ENTRIES {
            self.cache
                .retain(|_, (stored_at, _)| stored_at.elapsed() < TTL);
        }
        if self.cache.len() < MAX_ENTRIES {
            self.cache.insert(key, (Instant::now(), domains));
        }
    }
}

#[async_trait]
impl BuildingDirectory for TwinDirectory {
    async fn domains_of(&self, building_id: &str, claims: &str) -> anyhow::Result<Vec<String>> {
        let key = (building_id.to_owned(), claims.to_owned());
        if let Some(domains) = self.cached(&key) {
            return Ok(domains);
        }

        let url = format!(
            "{}/domain/{}",
            self.base_url,
            urlencoding::encode(building_id)
        );
        let response = self
            .client
            .get(&url)
            .header(crate::types::identity::CLAIMS_HEADER, claims)
            .send()
            .await?;

        if !response.status().is_success() {
            anyhow::bail!(
                "digital-twin returned {} for {building_id}",
                response.status()
            );
        }

        let domains: Vec<String> = response.json().await?;
        // a building still being created has no owner yet: keeping that would lock its members out
        if !domains.is_empty() {
            self.remember(key, domains.clone());
        }
        Ok(domains)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn domains_are_read_from_digital_twin() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/domain/b1"))
            .and(header("x-gateway-claims", "raw-claims"))
            .respond_with(ResponseTemplate::new(200).set_body_json(vec!["eng", "ops"]))
            .mount(&server)
            .await;

        let directory = TwinDirectory::new(server.uri());
        let domains = directory.domains_of("b1", "raw-claims").await.unwrap();
        assert_eq!(domains, vec!["eng".to_owned(), "ops".to_owned()]);
    }

    #[tokio::test]
    async fn a_second_lookup_is_served_from_the_cache() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/domain/b1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(vec!["eng"]))
            .expect(1)
            .mount(&server)
            .await;

        let directory = TwinDirectory::new(server.uri());
        directory.domains_of("b1", "raw").await.unwrap();
        directory.domains_of("b1", "raw").await.unwrap();
    }

    #[tokio::test]
    async fn one_callers_answer_is_never_given_to_another() {
        let server = MockServer::start().await;
        for (claims, domain) in [("ada", "eng"), ("grace", "ops")] {
            Mock::given(method("GET"))
                .and(path("/domain/b1"))
                .and(header("x-gateway-claims", claims))
                .respond_with(ResponseTemplate::new(200).set_body_json(vec![domain]))
                .mount(&server)
                .await;
        }

        let directory = TwinDirectory::new(server.uri());
        assert_eq!(directory.domains_of("b1", "ada").await.unwrap(), ["eng"]);
        assert_eq!(directory.domains_of("b1", "grace").await.unwrap(), ["ops"]);
    }

    #[tokio::test]
    async fn an_empty_answer_is_asked_again() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/domain/b1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(Vec::<String>::new()))
            .expect(2)
            .mount(&server)
            .await;

        let directory = TwinDirectory::new(server.uri());
        directory.domains_of("b1", "raw").await.unwrap();
        directory.domains_of("b1", "raw").await.unwrap();
    }

    #[tokio::test]
    async fn a_twin_that_hangs_past_the_timeout_is_an_error() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/domain/b1"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(vec!["eng"])
                    .set_delay(Duration::from_secs(2)),
            )
            .mount(&server)
            .await;

        let directory = TwinDirectory::with_timeout(server.uri(), Duration::from_millis(100));
        assert!(directory.domains_of("b1", "raw").await.is_err());
    }

    #[tokio::test]
    async fn a_failed_lookup_is_an_error_and_is_not_cached() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/domain/b1"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&server)
            .await;

        let directory = TwinDirectory::new(server.uri());
        assert!(directory.domains_of("b1", "raw").await.is_err());
        assert!(directory.cache.is_empty());
    }

    #[test]
    fn a_full_cache_drops_expired_answers_and_never_grows_past_its_limit() {
        let directory = TwinDirectory::new(String::new());
        let key = |n: usize| ("b1".to_owned(), n.to_string());
        let expired = Instant::now().checked_sub(TTL).unwrap();
        for n in 0..MAX_ENTRIES {
            let stored_at = if n == 0 { expired } else { Instant::now() };
            directory.cache.insert(key(n), (stored_at, vec![]));
        }

        directory.remember(key(MAX_ENTRIES), vec![]);
        assert!(directory.cached(&key(MAX_ENTRIES)).is_some());

        directory.remember(key(MAX_ENTRIES + 1), vec![]);
        assert!(directory.cached(&key(MAX_ENTRIES + 1)).is_none());
        assert_eq!(directory.cache.len(), MAX_ENTRIES);
    }
}
