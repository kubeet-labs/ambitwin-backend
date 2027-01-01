use std::sync::Arc;

use crate::domain::{Audience, DomainError, Notification};
use crate::service::ports::{AlertHistory, PreferenceStore};

pub struct History {
    pub alerts: Arc<dyn AlertHistory>,
    pub preferences: Arc<dyn PreferenceStore>,
}

impl History {
    /// The alerts the account wants, in the domains it belongs to now, and when it last looked.
    pub async fn of_account(
        &self,
        account_id: &str,
        audience: &Audience,
    ) -> Result<(Vec<Notification>, Option<String>), DomainError> {
        let choices = self.preferences.find_by_account(account_id).await?;
        // a choice outlives its membership
        let current = choices
            .into_iter()
            .filter(|choice| audience.permits(&choice.domain_name));
        let wanted: Vec<_> = current
            .map(|choice| {
                let switched_on = choice.preferences.into_iter().filter(|p| p.is_subscribed);
                let metrics = switched_on.map(|p| p.notification_type).collect();
                (choice.domain_name, metrics)
            })
            .collect();
        let alerts = self.alerts.latest(&wanted).await?;
        Ok((alerts, self.alerts.seen_until(account_id).await?))
    }

    pub async fn mark_seen(&self, account_id: &str) -> Result<(), DomainError> {
        Ok(self.alerts.mark_seen(account_id).await?)
    }
}
