use anyhow::{anyhow, Result};
use chrono::{DateTime, Utc};
use serde::Deserialize;
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct AgentResponse {
    pub id: Uuid,
    pub name: String,
    pub status: AgentStatus,
    #[serde(default)]
    pub activity: ActivityState,
    pub config: AgentConfig,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backend_type: Option<String>,
    #[serde(default)]
    pub built_in: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AgentStatus {
    Pending,
    Running,
    Stopped,
    Failed,
}

impl std::fmt::Display for AgentStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Pending => write!(f, "pending"),
            Self::Running => write!(f, "running"),
            Self::Stopped => write!(f, "stopped"),
            Self::Failed => write!(f, "failed"),
        }
    }
}

#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ActivityState {
    #[default]
    Idle,
    Busy,
}

impl std::fmt::Display for ActivityState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Idle => write!(f, "idle"),
            Self::Busy => write!(f, "busy"),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct AgentConfig {
    pub working_dir: String,
    pub model: Option<String>,
    pub shell: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PaginatedResponse<T> {
    items: Vec<T>,
    total: usize,
}

pub struct OrchestratorClient {
    base_url: String,
    http: reqwest::Client,
}

impl OrchestratorClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            http: reqwest::Client::new(),
        }
    }

    /// List agents, optionally filtered by status string.
    pub async fn list_agents(
        &self,
        status: Option<&str>,
    ) -> Result<(Vec<AgentResponse>, usize)> {
        let mut url = format!("{}/agents?limit=50", self.base_url);
        if let Some(s) = status {
            url.push_str(&format!("&status={s}"));
        }
        let resp = self.http.get(&url).send().await?.error_for_status()?;
        let page: PaginatedResponse<AgentResponse> = resp.json().await?;
        let total = page.total;
        Ok((page.items, total))
    }

    /// Get a single agent by UUID.
    pub async fn get_agent(&self, id: Uuid) -> Result<AgentResponse> {
        let url = format!("{}/agents/{id}", self.base_url);
        let resp = self.http.get(&url).send().await?.error_for_status()?;
        Ok(resp.json().await?)
    }

    /// Find an agent by name (case-insensitive). Lists all agents and filters locally.
    pub async fn find_agent_by_name(&self, name: &str) -> Result<AgentResponse> {
        let name_lower = name.to_lowercase();
        let mut offset = 0usize;
        loop {
            let url =
                format!("{}/agents?limit=200&offset={offset}", self.base_url);
            let resp = self.http.get(&url).send().await?.error_for_status()?;
            let page: PaginatedResponse<AgentResponse> = resp.json().await?;
            if let Some(agent) =
                page.items.iter().find(|a| a.name.to_lowercase() == name_lower)
            {
                return Ok(agent.clone());
            }
            offset += page.items.len();
            if offset >= page.total || page.items.is_empty() {
                break;
            }
        }
        Err(anyhow!("no agent named '{name}' found"))
    }

    /// WebSocket stream URL for connecting to the orchestrator stream.
    pub fn stream_url(&self) -> String {
        self.base_url
            .replacen("http://", "ws://", 1)
            .replacen("https://", "wss://", 1)
            + "/stream"
    }
}
