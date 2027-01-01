use std::time::Duration;

use mongodb::bson::doc;
use mongodb::options::{ClientOptions, IndexOptions};
use mongodb::{Client, Collection, Database, IndexModel};

pub const WEB_PUSH_SUBSCRIPTIONS: &str = "webpushsubscriptions";
pub const NOTIFICATION_SUBSCRIPTIONS: &str = "notificationsubscriptions";
pub const ALERTS: &str = "alerts";
pub const ALERTS_SEEN: &str = "alertsseen";

/// The longest range the charts show.
const ALERTS_KEPT_FOR: Duration = Duration::from_secs(30 * 24 * 60 * 60);

pub async fn connect(uri: &str) -> anyhow::Result<Database> {
    let options = ClientOptions::parse(uri).await?;
    let db_name = options
        .default_database
        .clone()
        .unwrap_or_else(|| "notificationdb".to_string());
    let database = Client::with_options(options)?.database(&db_name);

    let subscriptions = database.collection::<mongodb::bson::Document>(WEB_PUSH_SUBSCRIPTIONS);
    delete_records_without_an_account_id(&subscriptions).await?;
    subscriptions
        .create_index(unique(doc! { "endpoint": 1 }))
        .await?;
    subscriptions
        .create_index(IndexModel::builder().keys(doc! { "accountId": 1 }).build())
        .await?;
    drop_index_if_present(&subscriptions, "accountName_1").await?;

    let preferences = database.collection::<mongodb::bson::Document>(NOTIFICATION_SUBSCRIPTIONS);
    delete_records_without_an_account_id(&preferences).await?;
    preferences
        .create_index(unique(doc! { "accountId": 1, "domainName": 1 }))
        .await?;
    // still unique on a field no longer written, it would allow one record per domain
    drop_index_if_present(&preferences, "accountName_1_domainName_1").await?;
    preferences
        .create_index(IndexModel::builder().keys(doc! { "domainName": 1 }).build())
        .await?;

    let alerts = database.collection::<mongodb::bson::Document>(ALERTS);
    let expiry = IndexOptions::builder()
        .expire_after(ALERTS_KEPT_FOR)
        .build();
    let listing = doc! { "domainName": 1, "notification.metric": 1, "at": -1 };
    alerts
        .create_indexes([
            IndexModel::builder().keys(listing).build(),
            IndexModel::builder()
                .keys(doc! { "at": 1 })
                .options(expiry)
                .build(),
        ])
        .await?;

    Ok(database)
}

/// They hold only a display name, which cannot say whose they are.
async fn delete_records_without_an_account_id(
    collection: &Collection<mongodb::bson::Document>,
) -> anyhow::Result<()> {
    collection
        .delete_many(doc! { "accountId": { "$exists": false } })
        .await?;
    Ok(())
}

async fn drop_index_if_present(
    collection: &Collection<mongodb::bson::Document>,
    name: &str,
) -> anyhow::Result<()> {
    if collection
        .list_index_names()
        .await?
        .iter()
        .any(|index| index == name)
    {
        collection.drop_index(name).await?;
    }
    Ok(())
}

fn unique(keys: mongodb::bson::Document) -> IndexModel {
    IndexModel::builder()
        .keys(keys)
        .options(IndexOptions::builder().unique(true).build())
        .build()
}
