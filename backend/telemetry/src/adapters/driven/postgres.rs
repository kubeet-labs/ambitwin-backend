mod buildings;
mod readings;
mod sensors;
mod thresholds;

pub use buildings::PgBuildings;
pub use readings::PgReadings;
pub use sensors::PgSensors;
pub use thresholds::PgThresholds;

use sqlx::types::time::OffsetDateTime;

pub fn to_timestamp(ms: i64) -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp_nanos(i128::from(ms) * 1_000_000)
        .unwrap_or(OffsetDateTime::UNIX_EPOCH)
}

pub fn to_ms(timestamp: OffsetDateTime) -> i64 {
    (timestamp.unix_timestamp_nanos() / 1_000_000) as i64
}
