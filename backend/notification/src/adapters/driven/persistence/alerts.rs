use anyhow::Context;
use async_trait::async_trait;
use futures::TryStreamExt;
use mongodb::bson::{DateTime, Document, doc, to_bson};
use mongodb::options::ReturnDocument;
use mongodb::{Collection, Database};
use serde::Deserialize;

use crate::adapters::driven::persistence::db::{ALERTS, ALERTS_SEEN};
use crate::domain::{BREACH_GAP_MILLIS, Notification, iso8601};
use crate::service::ports::AlertHistory;

/// What the bell shows at most.
const LISTED: i64 = 100;

/// One breach in one domain, with its last message.
#[derive(Deserialize)]
struct Breach {
    #[serde(rename = "_id")]
    id: String,
    since: String,
    notification: Notification,
}

impl From<Breach> for Notification {
    fn from(breach: Breach) -> Self {
        Notification {
            breach_id: Some(breach.id),
            since: Some(breach.since),
            ..breach.notification
        }
    }
}

pub struct MongoAlerts {
    breaches: Collection<Breach>,
    seen: Collection<Document>,
}

impl MongoAlerts {
    pub fn new(database: &Database) -> Self {
        MongoAlerts {
            breaches: database.collection(ALERTS),
            seen: database.collection(ALERTS_SEEN),
        }
    }
}

#[async_trait]
impl AlertHistory for MongoAlerts {
    async fn keep(&self, key: &str, sent: &Notification) -> anyhow::Result<Notification> {
        let at = DateTime::parse_rfc3339_str(&sent.timestamp)?;
        let still_open = DateTime::from_millis(at.timestamp_millis() - BREACH_GAP_MILLIS);
        let kept = self
            .breaches
            .find_one_and_update(
                doc! {
                    "domainName": { "$eq": &sent.domain_name },
                    "key": { "$eq": key },
                    "at": { "$gte": still_open },
                },
                doc! {
                    "$set": { "at": at, "notification": to_bson(sent)? },
                    "$setOnInsert": { "_id": &sent.id, "since": &sent.timestamp },
                },
            )
            .upsert(true)
            .return_document(ReturnDocument::After)
            .await?
            .context("an upsert returns its document")?;
        Ok(kept.into())
    }

    async fn latest(&self, wanted: &[(String, Vec<String>)]) -> anyhow::Result<Vec<Notification>> {
        // $or refuses an empty list
        if wanted.is_empty() {
            return Ok(Vec::new());
        }
        let any_of: Vec<Document> = wanted
            .iter()
            .map(|(domain_name, metrics)| {
                doc! { "domainName": domain_name, "notification.metric": { "$in": metrics } }
            })
            .collect();
        let newest = self
            .breaches
            .find(doc! { "$or": any_of })
            .sort(doc! { "at": -1 })
            .limit(LISTED)
            .await?;
        Ok(newest.map_ok(Notification::from).try_collect().await?)
    }

    async fn seen_until(&self, account_id: &str) -> anyhow::Result<Option<String>> {
        let seen = self.seen.find_one(doc! { "_id": account_id }).await?;
        Ok(seen.and_then(|seen| seen.get_str("at").map(str::to_owned).ok()))
    }

    async fn mark_seen(&self, account_id: &str) -> anyhow::Result<()> {
        let now = iso8601(DateTime::now().timestamp_millis());
        self.seen
            .update_one(doc! { "_id": account_id }, doc! { "$set": { "at": now } })
            .upsert(true)
            .await?;
        Ok(())
    }
}
