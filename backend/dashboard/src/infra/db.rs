use axum::http::StatusCode;
use futures::TryStreamExt;
use mongodb::{
    Client, Collection, IndexModel,
    bson::doc,
    options::{ClientOptions, IndexOptions},
};
use std::time::Duration;

use crate::models::PreferenceDocument;

// the driver waits 30 s for a lost MongoDB; digital-twin's call to init gives up after 5
const SAVE_TIMEOUT: Duration = Duration::from_secs(2);

pub async fn connect(uri: &str) -> anyhow::Result<Collection<PreferenceDocument>> {
    let options = ClientOptions::parse(uri).await?;
    let client = Client::with_options(options)?;
    let collection = client
        .database("ambitwin")
        .collection::<PreferenceDocument>("preferences");

    // one document per building: the `$set` upserts rely on it
    let index = IndexModel::builder()
        .keys(doc! { "building_id": 1 })
        .options(IndexOptions::builder().unique(true).build())
        .build();
    collection.create_index(index).await?;

    Ok(collection)
}

/// Fetches every preference document. Called once at startup to seed in-memory DashMap.
pub async fn load_all(
    collection: &Collection<PreferenceDocument>,
) -> anyhow::Result<Vec<PreferenceDocument>> {
    let cursor = collection.find(doc! {}).await?;
    Ok(cursor.try_collect().await?)
}

/// Waits for `write` to end: `503` when it fails or takes over 2 s.
// spawned: the driver must not be dropped halfway, by the timeout or by a caller who leaves
pub async fn finish(
    write: impl Future<Output = anyhow::Result<()>> + Send + 'static,
) -> Result<(), StatusCode> {
    let outcome = async { tokio::time::timeout(SAVE_TIMEOUT, tokio::spawn(write)).await?? };
    outcome.await.map_err(|error| {
        log::error!("preferences not saved: {error:#}");
        StatusCode::SERVICE_UNAVAILABLE
    })
}

/// Upserts a single building's columns, leaving its cards as they are.
pub async fn upsert_columns(
    collection: &Collection<PreferenceDocument>,
    building_id: &str,
    allowed_columns: &[String],
) -> anyhow::Result<()> {
    set_field(
        collection,
        building_id,
        doc! { "allowed_columns": allowed_columns },
    )
    .await
}

/// Upserts a single building's cards, leaving its columns as they are.
pub async fn upsert_cards(
    collection: &Collection<PreferenceDocument>,
    building_id: &str,
    cards: &[String],
) -> anyhow::Result<()> {
    set_field(collection, building_id, doc! { "cards": cards }).await
}

// `$set`, not a replace: columns and cards are saved apart, and a replace would drop the other
async fn set_field(
    collection: &Collection<PreferenceDocument>,
    building_id: &str,
    field: mongodb::bson::Document,
) -> anyhow::Result<()> {
    collection
        .update_one(doc! { "building_id": building_id }, doc! { "$set": field })
        .upsert(true)
        .await?;
    Ok(())
}
