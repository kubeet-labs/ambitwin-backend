use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use async_trait::async_trait;

use crate::domain::{
    AccountPreferences, Notification, Preference, PreferenceUpdate, WebPushSubscription,
};
use crate::service::ports::{
    AlertHistory, Clock, Cooldown, DomainDirectory, MemberDirectory, NotificationBus,
    PreferenceStore, PushOutcome, PushSender, SubscriptionStore,
};

#[derive(Default)]
pub struct InMemorySubscriptions {
    pub subscriptions: Mutex<Vec<WebPushSubscription>>,
}

#[async_trait]
impl SubscriptionStore for InMemorySubscriptions {
    async fn upsert(&self, subscription: &WebPushSubscription) -> anyhow::Result<()> {
        let mut stored = self.subscriptions.lock().unwrap();
        stored.retain(|stored_subscription| stored_subscription.endpoint != subscription.endpoint);
        stored.push(subscription.clone());
        Ok(())
    }

    async fn find_by_accounts(
        &self,
        account_ids: &[String],
    ) -> anyhow::Result<Vec<WebPushSubscription>> {
        Ok(self
            .subscriptions
            .lock()
            .unwrap()
            .iter()
            .filter(|subscription| account_ids.contains(&subscription.account_id))
            .cloned()
            .collect())
    }

    async fn delete_by_endpoint(&self, endpoint: &str) -> anyhow::Result<()> {
        self.subscriptions
            .lock()
            .unwrap()
            .retain(|subscription| subscription.endpoint != endpoint);
        Ok(())
    }
}

#[derive(Default)]
pub struct InMemoryPreferences {
    pub records: Mutex<Vec<AccountPreferences>>,
    pub fails: AtomicBool,
}

#[async_trait]
impl PreferenceStore for InMemoryPreferences {
    async fn find_by_account(&self, account_id: &str) -> anyhow::Result<Vec<AccountPreferences>> {
        Ok(self
            .records
            .lock()
            .unwrap()
            .iter()
            .filter(|record| record.account_id == account_id)
            .cloned()
            .collect())
    }

    async fn set(&self, update: &PreferenceUpdate) -> anyhow::Result<()> {
        let mut records = self.records.lock().unwrap();
        let record = match records.iter_mut().find(|record| {
            record.account_id == update.account_id && record.domain_name == update.domain_name
        }) {
            Some(existing) => existing,
            None => {
                records.push(AccountPreferences {
                    account_id: update.account_id.clone(),
                    domain_name: update.domain_name.clone(),
                    preferences: Vec::new(),
                    created_at: "1970-01-01T00:00:00.000Z".to_string(),
                });
                records.last_mut().unwrap()
            }
        };
        record
            .preferences
            .retain(|preference| preference.notification_type != update.notification_type);
        record.preferences.push(Preference {
            notification_type: update.notification_type.clone(),
            is_subscribed: update.enabled,
        });
        Ok(())
    }

    async fn accounts_subscribed_to(
        &self,
        domain_name: &str,
        notification_type: &str,
    ) -> anyhow::Result<Vec<String>> {
        if self.fails.load(Ordering::Relaxed) {
            anyhow::bail!("MongoDB is down");
        }
        let mut accounts: Vec<String> = Vec::new();
        for record in self.records.lock().unwrap().iter() {
            let matches = record.domain_name == domain_name
                && record.preferences.iter().any(|preference| {
                    preference.is_subscribed && preference.notification_type == notification_type
                });
            if matches && !accounts.contains(&record.account_id) {
                accounts.push(record.account_id.clone());
            }
        }
        Ok(accounts)
    }
}

#[derive(Default)]
pub struct RecordingBus {
    pub published: Mutex<Vec<Notification>>,
    pub fails: AtomicBool,
}

#[async_trait]
impl NotificationBus for RecordingBus {
    async fn publish(&self, notification: &Notification) -> anyhow::Result<()> {
        if self.fails.load(Ordering::Relaxed) {
            anyhow::bail!("Redis is down");
        }
        self.published.lock().unwrap().push(notification.clone());
        Ok(())
    }
}

/// One breach per key and domain that never ends: only MongoDB's store knows the time.
#[derive(Default)]
pub struct InMemoryHistory {
    pub breaches: Mutex<Vec<(String, Notification)>>,
    pub seen: Mutex<HashSet<String>>,
    pub fails: AtomicBool,
}

#[async_trait]
impl AlertHistory for InMemoryHistory {
    async fn keep(&self, key: &str, sent: &Notification) -> anyhow::Result<Notification> {
        if self.fails.load(Ordering::Relaxed) {
            anyhow::bail!("MongoDB is down");
        }
        let mut breaches = self.breaches.lock().unwrap();
        let open = breaches
            .iter()
            .position(|(known, last)| known == key && last.domain_name == sent.domain_name)
            .map(|index| breaches.remove(index).1);
        let (breach_id, since) = match open {
            Some(last) => (last.breach_id, last.since),
            None => (Some(sent.id.clone()), Some(sent.timestamp.clone())),
        };
        let kept = Notification {
            breach_id,
            since,
            ..sent.clone()
        };
        breaches.push((key.to_string(), kept.clone()));
        Ok(kept)
    }

    async fn latest(&self, wanted: &[(String, Vec<String>)]) -> anyhow::Result<Vec<Notification>> {
        let mut listed: Vec<Notification> = Vec::new();
        for (_, last) in self.breaches.lock().unwrap().iter().rev() {
            let metric = last.metric.clone().unwrap();
            if wanted
                .iter()
                .any(|(domain, metrics)| *domain == last.domain_name && metrics.contains(&metric))
            {
                listed.push(last.clone());
            }
        }
        Ok(listed)
    }

    async fn seen_until(&self, account_id: &str) -> anyhow::Result<Option<String>> {
        let seen = self.seen.lock().unwrap().contains(account_id);
        Ok(seen.then(|| "2025-09-07T13:22:00.000Z".to_string()))
    }

    async fn mark_seen(&self, account_id: &str) -> anyhow::Result<()> {
        self.seen.lock().unwrap().insert(account_id.to_string());
        Ok(())
    }
}

#[derive(Default)]
pub struct InMemoryCooldown {
    pub taken: Mutex<HashMap<String, u64>>,
}

#[async_trait]
impl Cooldown for InMemoryCooldown {
    async fn take(&self, key: &str, seconds: u64) -> anyhow::Result<bool> {
        let mut taken = self.taken.lock().unwrap();
        let free = !taken.contains_key(key);
        taken.entry(key.to_string()).or_insert(seconds);
        Ok(free)
    }

    async fn release(&self, key: &str) -> anyhow::Result<()> {
        self.taken.lock().unwrap().remove(key);
        Ok(())
    }
}

#[derive(Default)]
pub struct StubDirectory {
    pub domains: HashMap<String, Vec<String>>,
    pub fails: bool,
    pub calls: Mutex<Vec<String>>,
}

impl StubDirectory {
    pub fn returning(building: &str, domains: &[&str]) -> Self {
        StubDirectory {
            domains: HashMap::from([(
                building.to_string(),
                domains.iter().map(|domain| domain.to_string()).collect(),
            )]),
            ..Self::default()
        }
    }

    pub fn failing() -> Self {
        StubDirectory {
            fails: true,
            ..Self::default()
        }
    }

    pub fn empty() -> Self {
        Self::default()
    }
}

#[async_trait]
impl DomainDirectory for StubDirectory {
    async fn domains_for_building(&self, building_id: &str) -> anyhow::Result<Vec<String>> {
        self.calls.lock().unwrap().push(building_id.to_string());
        if self.fails {
            anyhow::bail!("Twin lookup failed for building {building_id}");
        }
        Ok(self.domains.get(building_id).cloned().unwrap_or_default())
    }
}

/// The members of every domain; `None` when tenancy cannot answer.
pub struct StubMembers(pub Option<Vec<&'static str>>);

#[async_trait]
impl MemberDirectory for StubMembers {
    async fn members_of(&self, domain_name: &str) -> anyhow::Result<HashSet<String>> {
        match &self.0 {
            Some(members) => Ok(members.iter().map(|id| id.to_string()).collect()),
            None => anyhow::bail!("tenancy is down, no members of {domain_name}"),
        }
    }
}

#[derive(Default)]
pub struct RecordingSender {
    pub sent: Mutex<Vec<(String, Notification)>>,
    pub gone: Vec<String>,
    pub failing: Vec<String>,
}

impl RecordingSender {
    pub fn with_gone(endpoints: &[&str]) -> Self {
        RecordingSender {
            gone: endpoints
                .iter()
                .map(|endpoint| endpoint.to_string())
                .collect(),
            ..Default::default()
        }
    }

    pub fn with_failing(endpoints: &[&str]) -> Self {
        RecordingSender {
            failing: endpoints
                .iter()
                .map(|endpoint| endpoint.to_string())
                .collect(),
            ..Default::default()
        }
    }

    pub fn endpoints(&self) -> Vec<String> {
        let mut endpoints: Vec<String> = self
            .sent
            .lock()
            .unwrap()
            .iter()
            .map(|(endpoint, _)| endpoint.clone())
            .collect();
        endpoints.sort();
        endpoints
    }
}

#[async_trait]
impl PushSender for RecordingSender {
    async fn send(
        &self,
        subscription: &WebPushSubscription,
        payload: &Notification,
    ) -> PushOutcome {
        self.sent
            .lock()
            .unwrap()
            .push((subscription.endpoint.clone(), payload.clone()));
        if self.gone.contains(&subscription.endpoint) {
            PushOutcome::SubscriptionGone
        } else if self.failing.contains(&subscription.endpoint) {
            PushOutcome::Failed
        } else {
            PushOutcome::Delivered
        }
    }
}

pub struct FrozenClock(pub i64);

impl Clock for FrozenClock {
    fn now_millis(&self) -> i64 {
        self.0
    }
}
