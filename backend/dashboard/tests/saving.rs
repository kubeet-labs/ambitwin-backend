//! A save against a real MongoDB (MONGO_URI): once it is answered, a restart would find it.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use claims_schema::{ClaimsPayload, Membership};
use dashboard::api::cards::{CardsBody, put_cards};
use dashboard::api::data::{UpdatePreferencesRequest, update_preferences};
use dashboard::api::init::init_building_preferences;
use dashboard::infra::{claims::GatewayClaims, db::load_all};
use dashboard::models::PreferenceDocument;
use dashboard::state::AppState;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::any};

/// Staff of `eng`, the domain the test digital-twin gives every building.
fn editor() -> GatewayClaims {
    GatewayClaims {
        payload: ClaimsPayload {
            sub: Some("u1".to_string()),
            memberships: vec![Membership {
                domain: "eng".to_string(),
                role: Some("business_staff".to_string()),
                external_id: None,
            }],
            ..ClaimsPayload::default()
        },
        raw: "caller-claims".to_string(),
    }
}

/// An empty collection named per test, so concurrent cases cannot see each other's documents.
async fn state(collection: &str) -> (AppState, MockServer) {
    let twin = MockServer::start().await;
    Mock::given(any())
        .respond_with(ResponseTemplate::new(200).set_body_json(["eng"]))
        .mount(&twin)
        .await;
    let uri =
        std::env::var("MONGO_URI").unwrap_or_else(|_| "mongodb://localhost:27017".to_string());
    let collection = mongodb::Client::with_uri_str(uri)
        .await
        .unwrap()
        .database("ambitwin_test")
        .collection::<PreferenceDocument>(collection);
    collection.drop().await.unwrap();
    (AppState::new(collection, twin.uri()), twin)
}

fn building() -> Path<String> {
    Path("b1".to_string())
}

fn strings(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

/// The one stored document, as a restart would load it.
async fn stored(state: &AppState) -> PreferenceDocument {
    let mut documents = load_all(&state.preferences_collection).await.unwrap();
    assert_eq!(documents.len(), 1);
    documents.remove(0)
}

#[tokio::test]
async fn answered_columns_are_in_mongodb_and_replace_the_old_ones() {
    let (state, _twin) = state("saving_columns").await;
    for columns in [&["old"][..], &["co2", "room_name"], &[]] {
        let body = Json(UpdatePreferencesRequest {
            allowed_columns: strings(columns),
        });
        let answer = update_preferences(editor(), State(state.clone()), building(), body).await;

        assert_eq!(answer.unwrap().active_columns, columns.len());
        assert_eq!(stored(&state).await.allowed_columns, columns);
        assert_eq!(*state.building_columns.get("b1").unwrap(), columns);
    }
}

#[tokio::test]
async fn answered_cards_are_in_mongodb_in_their_order() {
    let (state, _twin) = state("saving_cards").await;
    let cards = strings(&["alerts", "temperature", "rooms"]);
    let body = Json(CardsBody {
        cards: cards.clone(),
    });
    let answer = put_cards(editor(), State(state.clone()), building(), body).await;

    assert_eq!(answer, Ok(StatusCode::NO_CONTENT));
    assert_eq!(stored(&state).await.cards.as_ref(), Some(&cards));
    assert_eq!(*state.building_cards.get("b1").unwrap(), cards);
}

#[tokio::test]
async fn answered_starting_columns_are_in_mongodb() {
    let (state, _twin) = state("saving_init").await;
    let answer = init_building_preferences(editor(), building(), State(state.clone())).await;

    let defaults = ["room_name", "room_max_occupancy"];
    assert_eq!(answer, Ok(StatusCode::OK));
    assert_eq!(stored(&state).await.allowed_columns, defaults);
    assert_eq!(*state.building_columns.get("b1").unwrap(), defaults);
}
