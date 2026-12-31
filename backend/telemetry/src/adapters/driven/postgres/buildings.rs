use crate::kernel::ports::{BuildingStore, DeviceKeyStore};
use crate::types::building::{BuildingNames, RegisteredBuilding};
use async_trait::async_trait;
use sqlx::PgPool;
use std::collections::BTreeMap;

pub struct PgBuildings {
    pool: PgPool,
}

impl PgBuildings {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl BuildingStore for PgBuildings {
    async fn upsert(&self, building: &RegisteredBuilding) -> anyhow::Result<()> {
        let mut transaction = self.pool.begin().await?;

        sqlx::query(
            "insert into buildings (id, name) values ($1, $2)
             on conflict (id) do update set name = excluded.name",
        )
        .bind(&building.id)
        .bind(&building.name)
        .execute(&mut *transaction)
        .await?;

        // one row per id: a repeated one would fail the whole insert
        let rooms: BTreeMap<&str, &str> = building
            .rooms
            .iter()
            .map(|room| (room.id.as_str(), room.name.as_str()))
            .collect();
        let (room_ids, names): (Vec<&str>, Vec<&str>) = rooms.into_iter().unzip();
        sqlx::query("delete from building_rooms where building_id = $1 and room_id <> all($2)")
            .bind(&building.id)
            .bind(&room_ids)
            .execute(&mut *transaction)
            .await?;

        sqlx::query(
            "insert into building_rooms (building_id, room_id, name)
             select $1, room_id, name from unnest($2::text[], $3::text[]) as room (room_id, name)
             on conflict (building_id, room_id) do update set name = excluded.name",
        )
        .bind(&building.id)
        .bind(&room_ids)
        .bind(&names)
        .execute(&mut *transaction)
        .await?;

        transaction.commit().await?;
        Ok(())
    }

    async fn names_of(&self, building_id: &str) -> anyhow::Result<Option<BuildingNames>> {
        let Some(name) =
            sqlx::query_scalar::<_, String>("select name from buildings where id = $1")
                .bind(building_id)
                .fetch_optional(&self.pool)
                .await?
        else {
            return Ok(None);
        };
        let rooms: Vec<(String, String)> =
            sqlx::query_as("select room_id, name from building_rooms where building_id = $1")
                .bind(building_id)
                .fetch_all(&self.pool)
                .await?;
        Ok(Some(BuildingNames {
            name,
            rooms: rooms.into_iter().collect(),
        }))
    }
}

#[async_trait]
impl DeviceKeyStore for PgBuildings {
    async fn epoch(&self, building_id: &str) -> anyhow::Result<Option<i32>> {
        Ok(
            sqlx::query_scalar("select device_key_epoch from buildings where id = $1")
                .bind(building_id)
                .fetch_optional(&self.pool)
                .await?,
        )
    }

    async fn rotate(&self, building_id: &str) -> anyhow::Result<Option<i32>> {
        Ok(sqlx::query_scalar(
            "update buildings set device_key_epoch = device_key_epoch + 1 where id = $1
             returning device_key_epoch",
        )
        .bind(building_id)
        .fetch_optional(&self.pool)
        .await?)
    }
}
