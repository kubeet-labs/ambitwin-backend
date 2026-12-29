use std::collections::HashSet;

use async_trait::async_trait;

use crate::domain::{AccountPreferences, Notification, PreferenceUpdate, WebPushSubscription};

#[async_trait]
pub trait SubscriptionStore: Send + Sync {
    async fn upsert(&self, subscription: &WebPushSubscription) -> anyhow::Result<()>;
    async fn find_by_accounts(
        &self,
        account_ids: &[String],
    ) -> anyhow::Result<Vec<WebPushSubscription>>;
    async fn delete_by_endpoint(&self, endpoint: &str) -> anyhow::Result<()>;
}

#[async_trait]
pub trait PreferenceStore: Send + Sync {
    async fn find_by_account(&self, account_id: &str) -> anyhow::Result<Vec<AccountPreferences>>;
    async fn set(&self, update: &PreferenceUpdate) -> anyhow::Result<()>;
    async fn accounts_subscribed_to(
        &self,
        domain_name: &str,
        notification_type: &str,
    ) -> anyhow::Result<Vec<String>>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PushOutcome {
    Delivered,
    SubscriptionGone,
    Failed,
}

#[async_trait]
pub trait PushSender: Send + Sync {
    async fn send(&self, subscription: &WebPushSubscription, payload: &Notification)
    -> PushOutcome;
}

#[async_trait]
pub trait NotificationBus: Send + Sync {
    async fn publish(&self, notification: &Notification) -> anyhow::Result<()>;
}

#[async_trait]
pub trait Cooldown: Send + Sync {
    /// Starts the cooldown; false when it was already running.
    async fn take(&self, key: &str, seconds: u64) -> anyhow::Result<bool>;
    async fn release(&self, key: &str) -> anyhow::Result<()>;
}

#[async_trait]
pub trait DomainDirectory: Send + Sync {
    /// Every domain owning the building, asked as this service: answers are cached per
    /// building, so a caller's narrower view must never fill the cache.
    async fn domains_for_building(&self, building_name: &str) -> anyhow::Result<Vec<String>>;
}

#[async_trait]
pub trait MemberDirectory: Send + Sync {
    /// The ids of the accounts that belong to the domain now.
    async fn members_of(&self, domain_name: &str) -> anyhow::Result<HashSet<String>>;
}

pub trait Clock: Send + Sync {
    fn now_millis(&self) -> i64;
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now_millis(&self) -> i64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("system clock is after the unix epoch")
            .as_millis() as i64
    }
}
