use crate::kernel::ports::{BuildingStore, ThresholdStore};
use crate::kernel::registry::PluginRegistry;
use crate::types::error::DomainError;
use crate::types::threshold::{self, Bounds, Limit, TemperatureLimits};
use anyhow::Context;
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

#[derive(Clone)]
pub struct Thresholds {
    pub registry: Arc<PluginRegistry>,
    pub store: Arc<dyn ThresholdStore>,
    pub buildings: Arc<dyn BuildingStore>,
}

impl Thresholds {
    /// Refuses a set of patches that names an unknown end, or leaves a `min` above its `max`.
    pub(crate) async fn check(
        &self,
        building_id: &str,
        patches: &[Limit],
    ) -> Result<(), DomainError> {
        for patch in patches {
            self.check_ends(&patch.metric, &patch.bounds)?;
        }
        if patches.is_empty() {
            return Ok(());
        }

        let metrics: Vec<&str> = patches.iter().map(|p| p.metric.as_str()).collect();
        let mut limits: BTreeMap<(&str, Option<&str>), Bounds> = BTreeMap::new();
        let stored = self.store.stored(building_id, &metrics).await?;
        for limit in stored.iter().chain(patches) {
            limits
                .entry((&limit.metric, limit.room_id.as_deref()))
                .or_default()
                .extend(limit.bounds.clone());
        }

        let patched: HashSet<(&str, Option<&str>)> = patches
            .iter()
            .map(|p| (p.metric.as_str(), p.room_id.as_deref()))
            .collect();
        for ((metric, room_id), bounds) in &limits {
            // a room already wrong must not block edits elsewhere
            let touched =
                patched.contains(&(*metric, None)) || patched.contains(&(*metric, *room_id));
            let held_to = threshold::resolve(Some(bounds), limits.get(&(*metric, None)));
            if touched && held_to.as_ref().is_some_and(threshold::is_inverted) {
                let place = room_id.map_or("the building".to_owned(), |id| format!("room {id}"));
                return Err(DomainError::Validation(format!(
                    "{metric}: min is above max in {place}."
                )));
            }
        }
        Ok(())
    }

    fn check_ends(&self, metric: &str, patch: &Bounds) -> Result<(), DomainError> {
        let plugin = self.registry.require(metric)?;
        for (key, value) in patch {
            if !plugin.descriptor.limit.has(key) {
                return Err(DomainError::Validation(format!(
                    "{key}: not an end of {metric}'s limit."
                )));
            }
            if value.as_f64().is_none() {
                return Err(DomainError::Validation(format!(
                    "{key}: must be a finite number."
                )));
            }
        }
        Ok(())
    }

    pub async fn building_bounds(
        &self,
        metric: &str,
        building_id: &str,
    ) -> Result<Option<Bounds>, DomainError> {
        self.registry.require(metric)?;
        Ok(self.store.building_bounds(building_id, metric).await?)
    }

    /// `room_id: None` sets the building's own limit, which every room without one falls back to.
    pub async fn update(
        &self,
        metric: &str,
        building_id: &str,
        room_id: Option<&str>,
        patch: &Bounds,
    ) -> Result<Bounds, DomainError> {
        let patch = Limit {
            room_id: room_id.map(str::to_owned),
            metric: metric.to_owned(),
            bounds: patch.clone(),
        };
        let stored = self.save(building_id, &[patch]).await?;
        let limit = stored.into_iter().next().context("no limit was stored")?;
        Ok(limit.bounds)
    }

    /// Stores every room's patch, or none of them.
    pub async fn update_rooms(
        &self,
        metric: &str,
        building_id: &str,
        patches: &BTreeMap<String, Bounds>,
    ) -> Result<BTreeMap<String, Bounds>, DomainError> {
        let patches: Vec<Limit> = patches
            .iter()
            .map(|(room_id, bounds)| Limit {
                room_id: Some(room_id.clone()),
                metric: metric.to_owned(),
                bounds: bounds.clone(),
            })
            .collect();
        let stored = self.save(building_id, &patches).await?;
        Ok(stored
            .into_iter()
            .filter_map(|limit| Some((limit.room_id?, limit.bounds)))
            .collect())
    }

    async fn save(&self, building_id: &str, patches: &[Limit]) -> Result<Vec<Limit>, DomainError> {
        // shortcut: read, then write. Two edits at the same instant can still leave a min above
        // its max; lock the building's rows if that ever happens.
        self.check(building_id, patches).await?;
        self.require_rooms(building_id, patches).await?;
        Ok(self.store.merge(building_id, patches).await?)
    }

    async fn require_rooms(&self, building_id: &str, patches: &[Limit]) -> Result<(), DomainError> {
        let named: Vec<&String> = patches.iter().filter_map(|p| p.room_id.as_ref()).collect();
        if named.is_empty() {
            return Ok(());
        }
        let building = self.buildings.names_of(building_id).await?;
        let rooms = building.map(|b| b.rooms).unwrap_or_default();
        match named.into_iter().find(|id| !rooms.contains_key(*id)) {
            Some(id) => Err(DomainError::NotFound(format!(
                "room {id} is not in building {building_id}."
            ))),
            None => Ok(()),
        }
    }

    pub async fn temperature_limits(
        &self,
        building_id: &str,
    ) -> Result<Option<TemperatureLimits>, DomainError> {
        Ok(self.store.temperature_limits(building_id).await?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kernel::fakes::{FakeBuildings, FakeThresholds, fake_metric, row};
    use crate::types::building::{RegisteredBuilding, Room};
    use serde_json::json;

    struct Harness {
        store: Arc<FakeThresholds>,
        thresholds: Thresholds,
    }

    fn harness(store: FakeThresholds) -> Harness {
        let store = Arc::new(store);
        let registry = Arc::new(PluginRegistry::new(vec![fake_metric("fake")]).unwrap());
        let thresholds = Thresholds {
            registry,
            store: store.clone() as Arc<dyn ThresholdStore>,
            buildings: Arc::new(FakeBuildings {
                upserted: std::sync::Mutex::new(vec![RegisteredBuilding {
                    id: "b1".to_owned(),
                    name: "HQ".to_owned(),
                    rooms: vec![Room {
                        id: "r1".to_owned(),
                        name: "Lobby".to_owned(),
                    }],
                }]),
                refuse: false,
            }),
        };
        Harness { store, thresholds }
    }

    fn bounds(value: serde_json::Value) -> Bounds {
        value.as_object().cloned().unwrap()
    }

    #[tokio::test]
    async fn updating_a_room_threshold_is_readable_back_at_room_scope() {
        let h = harness(FakeThresholds::default());
        h.thresholds
            .update("fake", "b1", Some("r1"), &bounds(json!({ "max": 30.0 })))
            .await
            .unwrap();
        let resolved = h.store.resolve("b1", &[("fake", "r1")]).await.unwrap()[0]
            .clone()
            .unwrap();
        assert_eq!(resolved["max"], 30.0);
    }

    #[tokio::test]
    async fn updating_a_room_threshold_leaves_the_building_threshold_untouched() {
        let h = harness(FakeThresholds::with(vec![row(
            "b1",
            None,
            "fake",
            json!({ "max": 25.0 }),
        )]));
        h.thresholds
            .update("fake", "b1", Some("r1"), &bounds(json!({ "max": 30.0 })))
            .await
            .unwrap();
        let building = h
            .thresholds
            .building_bounds("fake", "b1")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(building["max"], 25.0);
        let other_room = h.store.resolve("b1", &[("fake", "r9")]).await.unwrap()[0]
            .clone()
            .unwrap();
        assert_eq!(other_room["max"], 25.0);
    }

    #[tokio::test]
    async fn updating_a_building_threshold_upserts_when_no_row_exists() {
        let h = harness(FakeThresholds::default());
        assert!(
            h.thresholds
                .building_bounds("fake", "b1")
                .await
                .unwrap()
                .is_none()
        );
        let stored = h
            .thresholds
            .update("fake", "b1", None, &bounds(json!({ "max": 25.0 })))
            .await
            .unwrap();
        assert_eq!(stored["max"], 25.0);
        assert_eq!(
            h.thresholds
                .building_bounds("fake", "b1")
                .await
                .unwrap()
                .unwrap()["max"],
            25.0
        );
    }

    #[tokio::test]
    async fn an_update_merges_into_the_bounds_already_stored() {
        let h = harness(FakeThresholds::with(vec![row(
            "b1",
            None,
            "fake",
            json!({ "max": 25.0 }),
        )]));
        let stored = h
            .thresholds
            .update("fake", "b1", None, &bounds(json!({ "min": 18.0 })))
            .await
            .unwrap();
        assert_eq!(stored["max"], 25.0);
        assert_eq!(stored["min"], 18.0);
    }

    // r9 was stored before a min above the max was refused
    #[tokio::test]
    async fn a_room_already_wrong_does_not_block_the_other_rooms() {
        let wrong = json!({ "min": 30.0, "max": 10.0 });
        let h = harness(FakeThresholds::with(vec![row(
            "b1",
            Some("r9"),
            "fake",
            wrong,
        )]));
        let patch = bounds(json!({ "max": 24.0 }));
        let edited = h.thresholds.update("fake", "b1", Some("r1"), &patch).await;
        assert_eq!(edited.unwrap()["max"], 24.0);
    }

    #[tokio::test]
    async fn an_unknown_sensor_type_is_not_found() {
        let h = harness(FakeThresholds::default());
        assert!(matches!(
            h.thresholds
                .building_bounds("noise", "b1")
                .await
                .unwrap_err(),
            DomainError::NotFound(_)
        ));
        assert!(matches!(
            h.thresholds
                .update("noise", "b1", None, &bounds(json!({ "max": 1.0 })))
                .await
                .unwrap_err(),
            DomainError::NotFound(_)
        ));
        assert!(h.store.rows.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_bound_key_the_plugin_does_not_declare_is_rejected() {
        let h = harness(FakeThresholds::default());
        let error = h
            .thresholds
            .update("fake", "b1", None, &bounds(json!({ "maxTemp": 25.0 })))
            .await
            .unwrap_err();
        assert!(matches!(error, DomainError::Validation(_)));
        assert!(h.store.rows.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn a_non_numeric_bound_is_rejected() {
        let h = harness(FakeThresholds::default());
        let error = h
            .thresholds
            .update("fake", "b1", Some("r1"), &bounds(json!({ "max": "hot" })))
            .await
            .unwrap_err();
        assert!(matches!(error, DomainError::Validation(_)));
        assert!(h.store.rows.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn the_temperature_limits_report_registered_rooms_even_when_they_have_no_bounds() {
        let h = harness(FakeThresholds {
            rows: std::sync::Mutex::new(vec![row(
                "b1",
                None,
                "temperature",
                json!({ "max": 25.0 }),
            )]),
            rooms: vec!["r1".to_owned(), "r2".to_owned()],
            refuse: false,
        });
        let view = h
            .thresholds
            .temperature_limits("b1")
            .await
            .unwrap()
            .unwrap();
        assert_eq!(view.max_temperature, Some(25.0));
        assert_eq!(view.rooms.len(), 2);
        assert_eq!(view.rooms[0].room_id, "r1");
        assert_eq!(view.rooms[0].max_temperature, None);
    }

    #[tokio::test]
    async fn the_temperature_limits_of_an_unregistered_building_are_absent() {
        let h = harness(FakeThresholds::default());
        assert!(
            h.thresholds
                .temperature_limits("b1")
                .await
                .unwrap()
                .is_none()
        );
    }
}
