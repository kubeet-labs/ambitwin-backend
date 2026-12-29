use std::collections::HashSet;
use std::sync::Arc;

use futures::future::join_all;

use crate::domain::{Notification, WebPushSubscription};
use crate::service::ports::{PreferenceStore, PushOutcome, PushSender, SubscriptionStore};

pub struct Push {
    subscriptions: Arc<dyn SubscriptionStore>,
    preferences: Arc<dyn PreferenceStore>,
    sender: Arc<dyn PushSender>,
}

impl Push {
    pub fn new(
        subscriptions: Arc<dyn SubscriptionStore>,
        preferences: Arc<dyn PreferenceStore>,
        sender: Arc<dyn PushSender>,
    ) -> Self {
        Push {
            subscriptions,
            preferences,
            sender,
        }
    }

    /// The devices of the domain's current `members` who switched the type on: a choice outlives its membership.
    pub async fn devices(
        &self,
        domain_name: &str,
        notification_type: &str,
        members: &HashSet<String>,
    ) -> anyhow::Result<Vec<WebPushSubscription>> {
        let mut accounts = self
            .preferences
            .accounts_subscribed_to(domain_name, notification_type)
            .await?;
        accounts.retain(|account_id| members.contains(account_id));
        self.subscriptions.find_by_accounts(&accounts).await
    }

    pub async fn send(&self, payload: &Notification, devices: &[WebPushSubscription]) {
        join_all(devices.iter().map(|device| self.deliver(device, payload))).await;
    }

    async fn deliver(&self, subscription: &WebPushSubscription, payload: &Notification) {
        if self.sender.send(subscription, payload).await == PushOutcome::SubscriptionGone
            && let Err(e) = self
                .subscriptions
                .delete_by_endpoint(&subscription.endpoint)
                .await
        {
            log::error!("Failed to drop a dead push subscription: {e:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{AccountPreferences, Preference, SubscriptionKeys, TEMPERATURE};
    use crate::service::fakes::{InMemoryPreferences, InMemorySubscriptions, RecordingSender};

    fn sample() -> Notification {
        crate::domain::notification(
            "n1".into(),
            0,
            crate::domain::Severity::Info,
            "t",
            "m",
            "d1",
        )
    }

    fn subscription(account: &str, endpoint: &str) -> WebPushSubscription {
        WebPushSubscription {
            account_id: account.to_string(),
            endpoint: endpoint.to_string(),
            keys: SubscriptionKeys {
                p256dh: "p".to_string(),
                auth: "a".to_string(),
            },
        }
    }

    fn preferences(
        account: &str,
        domain: &str,
        notification_type: &str,
        subscribed: bool,
    ) -> AccountPreferences {
        AccountPreferences {
            account_id: account.to_string(),
            domain_name: domain.to_string(),
            preferences: vec![Preference {
                notification_type: notification_type.to_string(),
                is_subscribed: subscribed,
            }],
            created_at: "1970-01-01T00:00:00.000Z".to_string(),
        }
    }

    struct Fixture {
        push: Push,
        subscriptions: Arc<InMemorySubscriptions>,
        sender: Arc<RecordingSender>,
    }

    fn fixture(sender: RecordingSender, records: Vec<AccountPreferences>) -> Fixture {
        let subscriptions = Arc::new(InMemorySubscriptions::default());
        let preferences = Arc::new(InMemoryPreferences::default());
        *preferences.records.lock().unwrap() = records;
        let sender = Arc::new(sender);
        Fixture {
            push: Push::new(subscriptions.clone(), preferences, sender.clone()),
            subscriptions,
            sender,
        }
    }

    async fn store(fixture: &Fixture, subscriptions: &[WebPushSubscription]) {
        for subscription in subscriptions {
            fixture.subscriptions.upsert(subscription).await.unwrap();
        }
    }

    async fn store_and_send(fixture: &Fixture, devices: &[WebPushSubscription]) {
        store(fixture, devices).await;
        fixture.push.send(&sample(), devices).await;
    }

    #[tokio::test]
    async fn a_gone_subscription_is_deleted() {
        let fixture = fixture(RecordingSender::with_gone(&["https://push/1"]), vec![]);
        store_and_send(&fixture, &[subscription("ada", "https://push/1")]).await;

        assert!(
            fixture
                .subscriptions
                .subscriptions
                .lock()
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn a_failed_send_leaves_the_subscription_in_place() {
        let fixture = fixture(RecordingSender::with_failing(&["https://push/1"]), vec![]);
        store_and_send(&fixture, &[subscription("ada", "https://push/1")]).await;

        assert_eq!(fixture.subscriptions.subscriptions.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn one_dead_endpoint_does_not_stop_the_rest_of_the_batch() {
        let fixture = fixture(RecordingSender::with_gone(&["https://push/1"]), vec![]);
        store_and_send(
            &fixture,
            &[
                subscription("ada", "https://push/1"),
                subscription("ada", "https://push/2"),
            ],
        )
        .await;

        assert_eq!(
            fixture.sender.endpoints(),
            vec!["https://push/1", "https://push/2"]
        );
        let remaining = fixture.subscriptions.subscriptions.lock().unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].endpoint, "https://push/2");
    }

    #[tokio::test]
    async fn only_devices_of_accounts_subscribed_to_that_type_are_picked() {
        let fixture = fixture(
            RecordingSender::default(),
            vec![
                preferences("ada", "d1", TEMPERATURE, true),
                preferences("bob", "d1", TEMPERATURE, false),
                preferences("cy", "d1", "humidity", true),
                preferences("dee", "d2", TEMPERATURE, true),
            ],
        );
        store(
            &fixture,
            &[
                subscription("ada", "https://push/ada"),
                subscription("ada", "https://push/ada-phone"),
                subscription("bob", "https://push/bob"),
                subscription("cy", "https://push/cy"),
                subscription("dee", "https://push/dee"),
            ],
        )
        .await;

        let members = ["ada", "bob", "cy"].map(String::from).into();
        let devices = fixture
            .push
            .devices("d1", TEMPERATURE, &members)
            .await
            .unwrap();

        let endpoints: Vec<&str> = devices.iter().map(|d| d.endpoint.as_str()).collect();
        assert_eq!(endpoints, ["https://push/ada", "https://push/ada-phone"]);
    }
}
