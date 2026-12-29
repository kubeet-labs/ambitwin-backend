use async_trait::async_trait;
use redis::aio::ConnectionManager;
use redis::{AsyncTypedCommands, ExistenceCheck, SetExpiry, SetOptions};

use crate::domain::{NOTIFICATIONS_CHANNEL, Notification};
use crate::service::ports::{Cooldown, NotificationBus};

#[derive(Clone)]
pub struct RedisBus {
    connection: ConnectionManager,
}

impl RedisBus {
    pub async fn connect(url: &str) -> anyhow::Result<Self> {
        let connection = ConnectionManager::new(redis::Client::open(url)?).await?;
        Ok(RedisBus { connection })
    }
}

#[async_trait]
impl NotificationBus for RedisBus {
    async fn publish(&self, notification: &Notification) -> anyhow::Result<()> {
        self.connection
            .clone()
            .publish(NOTIFICATIONS_CHANNEL, serde_json::to_string(notification)?)
            .await?;
        Ok(())
    }
}

#[async_trait]
impl Cooldown for RedisBus {
    async fn take(&self, key: &str, seconds: u64) -> anyhow::Result<bool> {
        let options = SetOptions::default()
            .conditional_set(ExistenceCheck::NX)
            .with_expiration(SetExpiry::EX(seconds));
        let mut connection = self.connection.clone();
        Ok(connection.set_options(key, "1", options).await?.is_some())
    }

    async fn release(&self, key: &str) -> anyhow::Result<()> {
        self.connection.clone().del(key).await?;
        Ok(())
    }
}
