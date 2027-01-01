use std::sync::Arc;

use crate::service::history::History;
use crate::service::preferences::Preferences;

#[derive(Clone)]
pub struct AppState {
    pub history: Arc<History>,
    pub preferences: Arc<Preferences>,
    pub vapid_public_key: String,
}
