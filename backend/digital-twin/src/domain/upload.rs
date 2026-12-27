use serde::{Deserialize, Serialize};
use twin_schema::StartingThresholds;

use super::Building;

#[derive(Debug, Clone)]
pub struct AcceptedUpload {
    pub id: String,
    pub building: Building,
    /// Telemetry owns them, so they travel with the upload and never with the building.
    pub thresholds: StartingThresholds,
    pub claims: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UploadStatus {
    Pending,
    Ready,
    Failed,
}
