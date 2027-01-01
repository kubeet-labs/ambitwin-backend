mod common;

use notification::adapters::driven::persistence::alerts::MongoAlerts;
use notification::adapters::driven::persistence::preferences::MongoPreferences;
use notification::adapters::driven::persistence::subscriptions::MongoSubscriptions;
use notification::domain::{Notification, PreferenceUpdate, Severity, WebPushSubscription};
use notification::service::ports::{
    AlertHistory, Clock, PreferenceStore, SubscriptionStore, SystemClock,
};

async fn stores() -> (MongoSubscriptions, MongoPreferences) {
    let database = common::fresh_database("notification_test_").await;
    (
        MongoSubscriptions::new(&database),
        MongoPreferences::new(&database),
    )
}

fn subscription(account: &str, endpoint: &str) -> WebPushSubscription {
    WebPushSubscription::new(account, Some(endpoint), Some("p256dh"), Some("auth")).unwrap()
}

fn update(account: &str, domain: &str, kind: &str, enabled: bool) -> PreferenceUpdate {
    PreferenceUpdate {
        account_id: account.into(),
        domain_name: domain.into(),
        notification_type: kind.into(),
        enabled,
    }
}

#[tokio::test]
async fn re_subscribing_the_same_endpoint_replaces_the_stored_row() {
    let (subscriptions, _) = stores().await;

    subscriptions
        .upsert(&subscription(
            "ada",
            "https://fcm.googleapis.com/fcm/send/1",
        ))
        .await
        .unwrap();
    subscriptions
        .upsert(&subscription(
            "grace",
            "https://fcm.googleapis.com/fcm/send/1",
        ))
        .await
        .unwrap();

    assert!(
        subscriptions
            .find_by_accounts(&["ada".to_string()])
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(
        subscriptions
            .find_by_accounts(&["grace".to_string()])
            .await
            .unwrap()
            .len(),
        1
    );
}

#[tokio::test]
async fn a_gone_endpoint_is_deleted() {
    let (subscriptions, _) = stores().await;
    subscriptions
        .upsert(&subscription(
            "ada",
            "https://fcm.googleapis.com/fcm/send/1",
        ))
        .await
        .unwrap();

    subscriptions
        .delete_by_endpoint("https://fcm.googleapis.com/fcm/send/1")
        .await
        .unwrap();

    assert!(
        subscriptions
            .find_by_accounts(&["ada".to_string()])
            .await
            .unwrap()
            .is_empty()
    );
}

#[tokio::test]
async fn repeated_writes_for_the_same_type_do_not_accumulate_duplicates() {
    let (_, preferences) = stores().await;

    preferences
        .set(&update("ada", "eng", "temperature", true))
        .await
        .unwrap();
    preferences
        .set(&update("ada", "eng", "temperature", false))
        .await
        .unwrap();

    let stored = preferences.find_by_account("ada").await.unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].preferences.len(), 1);
    assert!(!stored[0].preferences[0].is_subscribed);
}

#[tokio::test]
async fn distinct_types_coexist_on_one_account_and_domain() {
    let (_, preferences) = stores().await;

    preferences
        .set(&update("ada", "eng", "temperature", true))
        .await
        .unwrap();
    preferences
        .set(&update("ada", "eng", "occupancy", true))
        .await
        .unwrap();

    let stored = preferences.find_by_account("ada").await.unwrap();
    assert_eq!(stored[0].preferences.len(), 2);
}

#[tokio::test]
async fn concurrent_writes_for_the_same_type_store_it_once() {
    let (_, preferences) = stores().await;
    let updates: Vec<_> = (0..40)
        .map(|i| update("ada", "eng", "temperature", i % 2 == 0))
        .collect();

    futures::future::try_join_all(updates.iter().map(|update| preferences.set(update)))
        .await
        .unwrap();

    let stored = preferences.find_by_account("ada").await.unwrap();
    assert_eq!(stored[0].preferences.len(), 1);
}

#[tokio::test]
async fn reading_preferences_returns_only_that_accounts_records() {
    let (_, preferences) = stores().await;

    preferences
        .set(&update("ada", "eng", "temperature", true))
        .await
        .unwrap();
    preferences
        .set(&update("bob", "eng", "temperature", true))
        .await
        .unwrap();

    let stored = preferences.find_by_account("ada").await.unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].account_id, "ada");
}

#[tokio::test]
async fn a_stored_record_carries_a_javascript_shaped_timestamp() {
    let (_, preferences) = stores().await;
    preferences
        .set(&update("ada", "eng", "temperature", true))
        .await
        .unwrap();

    let created_at = preferences.find_by_account("ada").await.unwrap()[0]
        .created_at
        .clone();

    assert_eq!(created_at.len(), 24);
    assert!(created_at.ends_with('Z'));
    assert_eq!(&created_at[10..11], "T");
    assert_eq!(&created_at[19..20], ".");
}

#[tokio::test]
async fn only_subscribed_accounts_of_the_domain_are_returned() {
    let (_, preferences) = stores().await;
    preferences
        .set(&update("ada", "eng", "temperature", true))
        .await
        .unwrap();
    preferences
        .set(&update("grace", "eng", "temperature", false))
        .await
        .unwrap();
    preferences
        .set(&update("linus", "ops", "temperature", true))
        .await
        .unwrap();

    let accounts = preferences
        .accounts_subscribed_to("eng", "temperature")
        .await
        .unwrap();

    assert_eq!(accounts, vec!["ada".to_string()]);
}

async fn subscribed(preferences: &MongoPreferences, kind: &str) -> Vec<String> {
    let mut accounts = preferences
        .accounts_subscribed_to("eng", kind)
        .await
        .unwrap();
    accounts.sort();
    accounts
}

#[tokio::test]
async fn temperature_subscribers_get_each_new_metric_switched_on_exactly_once() {
    let (_, preferences) = stores().await;
    for (account, kind, enabled) in [
        ("ada", "temperature", true),
        ("grace", "temperature", false),
        ("linus", "temperature", true),
        ("linus", "co2", false),
    ] {
        preferences
            .set(&update(account, "eng", kind, enabled))
            .await
            .unwrap();
    }

    preferences.switch_on_new_metrics_once().await.unwrap();

    assert_eq!(subscribed(&preferences, "co2").await, vec!["ada"]);
    assert_eq!(
        subscribed(&preferences, "people_count").await,
        vec!["ada", "linus"]
    );

    preferences
        .set(&update("ada", "eng", "co2", false))
        .await
        .unwrap();
    preferences.switch_on_new_metrics_once().await.unwrap();

    assert!(subscribed(&preferences, "co2").await.is_empty());
}

#[tokio::test]
async fn records_known_only_by_name_are_dropped_with_their_unique_index() {
    use mongodb::IndexModel;
    use mongodb::bson::{Document, doc};
    use notification::adapters::driven::persistence::db;

    let database = common::fresh_database("notification_names_").await;
    let records = database.collection::<Document>(db::NOTIFICATION_SUBSCRIPTIONS);
    records.drop().await.unwrap();
    records
        .create_index(
            IndexModel::builder()
                .keys(doc! { "accountName": 1, "domainName": 1 })
                .options(
                    mongodb::options::IndexOptions::builder()
                        .unique(true)
                        .build(),
                )
                .build(),
        )
        .await
        .unwrap();
    for name in ["Ada", "Grace"] {
        records
            .insert_one(doc! { "accountName": name, "domainName": "eng", "preferences": [] })
            .await
            .unwrap();
    }

    let base =
        std::env::var("MONGO_URI").unwrap_or_else(|_| "mongodb://localhost:27017".to_string());
    let uri = format!("{}/{}", base.trim_end_matches('/'), database.name());
    let preferences = MongoPreferences::new(&db::connect(&uri).await.unwrap());

    assert_eq!(records.count_documents(doc! {}).await.unwrap(), 0);
    for account in ["ada", "grace"] {
        preferences
            .set(&update(account, "eng", "temperature", true))
            .await
            .unwrap();
    }
    assert_eq!(records.count_documents(doc! {}).await.unwrap(), 2);
}

const MINUTE: i64 = 60_000;

fn alert(domain: &str, metric: &str, at: i64) -> Notification {
    Notification {
        metric: Some(metric.to_string()),
        ..notification::domain::notification(
            format!("{domain}-{metric}-{at}"),
            at,
            Severity::Danger,
            "title",
            "message",
            domain,
        )
    }
}

fn wanted(domain: &str, metrics: &[&str]) -> (String, Vec<String>) {
    let metrics = metrics.iter().map(|metric| metric.to_string()).collect();
    (domain.to_string(), metrics)
}

#[tokio::test]
async fn a_breach_is_one_row_until_it_stays_silent_for_over_ten_minutes() {
    let alerts = MongoAlerts::new(&common::fresh_database("notification_alerts_").await);
    // a real time: MongoDB would delete an old one during the test
    let start = SystemClock.now_millis() - 60 * MINUTE;
    let keep = async |minute: i64| {
        let at = start + minute * MINUTE;
        let sent = alert("eng", "temperature", at);
        (alerts.keep("r1", &sent).await.unwrap(), sent)
    };

    let (first, first_sent) = keep(0).await;
    let (repeat, repeat_sent) = keep(10).await;
    let (later, later_sent) = keep(21).await;

    assert_eq!(first.breach_id.as_ref(), Some(&first_sent.id));
    assert_eq!(first.since.as_ref(), Some(&first_sent.timestamp));
    let expected_repeat = Notification {
        breach_id: first.breach_id,
        since: first.since,
        ..repeat_sent
    };
    assert_eq!(repeat, expected_repeat);
    assert_eq!(later.breach_id.as_ref(), Some(&later_sent.id));
    assert_eq!(later.since.as_ref(), Some(&later_sent.timestamp));
    let listed = alerts
        .latest(&[wanted("eng", &["temperature"])])
        .await
        .unwrap();
    assert_eq!(listed, [later, expected_repeat]);
}

#[tokio::test]
async fn a_breach_is_kept_apart_per_domain_and_listed_only_where_its_metric_is_wanted() {
    let alerts = MongoAlerts::new(&common::fresh_database("notification_alerts_").await);
    let now = SystemClock.now_millis();
    for (index, (domain, metric)) in [
        ("eng", "temperature"),
        ("eng", "co2"),
        ("ops", "temperature"),
        ("ops", "co2"),
    ]
    .into_iter()
    .enumerate()
    {
        let at = now + index as i64;
        let sent = alert(domain, metric, at);
        alerts.keep(metric, &sent).await.unwrap();
    }

    let listed = alerts
        .latest(&[
            wanted("eng", &["temperature"]),
            wanted("ops", &["co2"]),
            wanted("hr", &[]),
        ])
        .await
        .unwrap();

    let ids: Vec<_> = listed.iter().map(|alert| alert.id.clone()).collect();
    assert_eq!(
        ids,
        [
            format!("ops-co2-{}", now + 3),
            format!("eng-temperature-{now}")
        ]
    );
    assert!(alerts.latest(&[]).await.unwrap().is_empty());
}

#[tokio::test]
async fn the_last_time_an_account_looked_is_kept_per_account() {
    let alerts = MongoAlerts::new(&common::fresh_database("notification_alerts_").await);

    alerts.mark_seen("ada").await.unwrap();

    assert!(alerts.seen_until("ada").await.unwrap().is_some());
    assert_eq!(alerts.seen_until("grace").await.unwrap(), None);
}
