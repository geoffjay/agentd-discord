use std::sync::Arc;

use crate::{
    client::{notify::NotifyClient, orchestrator::OrchestratorClient},
    config::Config,
};

pub struct AppState {
    pub config: Config,
    pub orchestrator: OrchestratorClient,
    pub notify: NotifyClient,
}

impl AppState {
    pub fn new(config: Config) -> Arc<Self> {
        let orchestrator = OrchestratorClient::new(&config.agentd.orchestrator_url);
        let notify = NotifyClient::new(&config.agentd.notify_url);
        Arc::new(Self { config, orchestrator, notify })
    }
}
