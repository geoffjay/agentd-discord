use std::sync::Arc;

use crate::state::AppState;

pub struct Data {
    pub state: Arc<AppState>,
}

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Context<'a> = poise::Context<'a, Data, Error>;
