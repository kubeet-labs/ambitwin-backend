use std::collections::HashSet;
use std::fmt::Write;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use async_trait::async_trait;
use hmac::{Hmac, KeyInit, Mac};
use reqwest::Url;
use sha2::Sha256;

use crate::service::ports::MemberDirectory;

const TIMEOUT: Duration = Duration::from_secs(2);
const MIN_SECRET_BYTES: usize = 32;

pub struct TenancyDirectory {
    base_url: String,
    secret: String,
    client: reqwest::Client,
}

impl TenancyDirectory {
    /// `secret` is the key tenancy verifies internal calls with, at least 32 bytes.
    pub fn new(base_url: String, secret: String) -> anyhow::Result<Self> {
        if secret.len() < MIN_SECRET_BYTES {
            anyhow::bail!("INTERNAL_SIGNING_SECRET must be at least {MIN_SECRET_BYTES} bytes");
        }
        Ok(TenancyDirectory {
            base_url,
            secret,
            client: reqwest::Client::builder().timeout(TIMEOUT).build()?,
        })
    }
}

/// The signature Go's `auth-contracts` checks; `target` is the path with its query.
fn sign(secret: &str, method: &str, target: &str, timestamp: &str, body: &str) -> String {
    let mut mac =
        Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("hmac accepts keys of any length");
    mac.update(format!("{method}\n{target}\n{timestamp}\n{body}").as_bytes());
    mac.finalize()
        .into_bytes()
        .iter()
        .fold(String::new(), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

#[async_trait]
impl MemberDirectory for TenancyDirectory {
    async fn members_of(&self, domain_name: &str) -> anyhow::Result<HashSet<String>> {
        let target = format!(
            "/internal/members?domain={}",
            urlencoding::encode(domain_name)
        );
        let url = Url::parse(&format!("{}{target}", self.base_url))?;
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)?
            .as_secs()
            .to_string();
        let signature = sign(&self.secret, "GET", &target, &timestamp, "");

        let response = self
            .client
            .get(url)
            .header("X-Signature", signature)
            .header("X-Signature-Timestamp", timestamp)
            .send()
            .await?
            .error_for_status()?;
        Ok(response.json().await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{header_exists, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const SECRET: &str = "a-test-internal-secret-of-32-bytes";

    fn directory(server: &MockServer) -> TenancyDirectory {
        TenancyDirectory::new(server.uri(), SECRET.to_string()).unwrap()
    }

    #[test]
    fn the_signature_is_the_one_go_computes() {
        let call: std::collections::HashMap<String, String> = serde_json::from_str(include_str!(
            "../../../../../schemas/fixtures/service-signature.json"
        ))
        .unwrap();

        assert_eq!(
            sign(
                &call["secret"],
                &call["method"],
                &call["target"],
                &call["timestamp"],
                &call["body"]
            ),
            call["signature"]
        );
    }

    #[test]
    fn a_short_secret_is_refused() {
        assert!(TenancyDirectory::new(String::new(), "k".repeat(31)).is_err());
        assert!(TenancyDirectory::new(String::new(), "k".repeat(32)).is_ok());
    }

    #[tokio::test]
    async fn the_members_are_asked_for_with_a_signed_and_encoded_request() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/internal/members"))
            .and(query_param("domain", "a&b.example"))
            .and(header_exists("X-Signature"))
            .and(header_exists("X-Signature-Timestamp"))
            .respond_with(ResponseTemplate::new(200).set_body_json(["ada", "grace"]))
            .mount(&server)
            .await;

        let members = directory(&server).members_of("a&b.example").await.unwrap();

        assert_eq!(members, ["ada", "grace"].map(String::from).into());
    }

    #[tokio::test]
    async fn a_refusal_is_an_error_never_an_empty_domain() {
        for status in [403, 404, 500] {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .respond_with(ResponseTemplate::new(status))
                .mount(&server)
                .await;

            assert!(directory(&server).members_of("eng").await.is_err());
        }
    }

    #[tokio::test]
    async fn a_stalled_tenancy_times_out_instead_of_hanging() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_delay(TIMEOUT * 5))
            .mount(&server)
            .await;

        let started = std::time::Instant::now();
        assert!(directory(&server).members_of("eng").await.is_err());
        assert!(started.elapsed() < TIMEOUT * 3);
    }
}
