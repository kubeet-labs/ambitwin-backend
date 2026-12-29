use crate::infra::authz::require_edit;
use crate::infra::claims::GatewayClaims;
use crate::infra::db;
use crate::state::AppState;
use axum::{
    extract::{Path, State},
    http::StatusCode,
};

const DEFAULT_COLUMNS: &[&str] = &["room_name", "room_max_occupancy"];

/// `POST /preferences/init/{building_id}`: gives a new building its starting columns, called by
/// digital-twin with the creator's claims. Needs `Edit`: an entry makes the tunnel forward the
/// building's ticks. A building that already has columns keeps them.
pub async fn init_building_preferences(
    claims: GatewayClaims,
    Path(building_id): Path<String>,
    State(state): State<AppState>,
) -> Result<StatusCode, StatusCode> {
    require_edit(&state.twin, &claims, &building_id).await?;
    if state.building_columns.contains_key(&building_id) {
        return Ok(StatusCode::OK);
    }
    let defaults: Vec<String> = DEFAULT_COLUMNS
        .iter()
        .map(|column| column.to_string())
        .collect();
    db::finish(async move {
        db::upsert_columns(&state.preferences_collection, &building_id, &defaults).await?;
        state.building_columns.insert(building_id, defaults);
        Ok(())
    })
    .await?;
    Ok(StatusCode::OK)
}

#[cfg(test)]
mod tests {
    use super::init_building_preferences;
    use crate::api::testing::{claims, claims_in, make_state, state_with};
    use crate::infra::claims::GatewayClaims;
    use crate::state::AppState;
    use axum::extract::{Path, State};
    use axum::http::StatusCode;
    use axum::response::IntoResponse;

    async fn init(claims: GatewayClaims, building_id: &str, state: &AppState) -> StatusCode {
        init_building_preferences(claims, Path(building_id.to_string()), State(state.clone()))
            .await
            .into_response()
            .status()
    }

    #[tokio::test]
    async fn starting_columns_mongodb_does_not_take_answer_503_and_are_not_kept() {
        let (state, _twin) = make_state().await;
        assert_eq!(
            init(claims(), "bldg-1", &state).await,
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert!(state.building_columns.is_empty());
    }

    #[tokio::test]
    async fn second_init_for_same_building_is_idempotent() {
        let (state, _twin) = make_state().await;
        state
            .building_columns
            .insert("bldg-1".to_string(), vec!["custom-col".to_string()]);

        init(claims(), "bldg-1", &state).await;

        let columns = state.building_columns.get("bldg-1").unwrap();
        assert_eq!(*columns, vec!["custom-col"]);
    }

    // an entry makes the tunnel forward the building's ticks, so only its editors may create one
    #[tokio::test]
    async fn someone_who_may_not_edit_the_building_cannot_start_its_columns() {
        let (state, _twin) = make_state().await;
        for caller in [
            claims_in("sales", "business_admin"),
            claims_in("eng", "standard_customer"),
        ] {
            assert_eq!(init(caller, "bldg-1", &state).await, StatusCode::FORBIDDEN);
        }
        assert!(state.building_columns.is_empty());
    }

    #[tokio::test]
    async fn no_columns_are_started_when_digital_twin_cannot_say_who_may_edit() {
        let (state, _twin) = state_with(true).await;
        assert_eq!(
            init(claims(), "bldg-1", &state).await,
            StatusCode::SERVICE_UNAVAILABLE
        );
        assert!(state.building_columns.is_empty());
    }
}
