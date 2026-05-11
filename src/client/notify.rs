use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Deserialize)]
#[allow(dead_code)]
pub struct Notification {
    pub id: Uuid,
    pub title: String,
    pub message: String,
    pub priority: NotificationPriority,
    pub status: NotificationStatus,
    pub source: NotificationSource,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationPriority {
    Low,
    Normal,
    High,
    Urgent,
}

impl NotificationPriority {
    pub fn config_key(self) -> &'static str {
        match self {
            Self::Low => "notification.low",
            Self::Normal => "notification.normal",
            Self::High => "notification.high",
            Self::Urgent => "notification.urgent",
        }
    }

    /// Discord embed color for this priority.
    pub fn color(self) -> u32 {
        match self {
            Self::Urgent => 0xe74c3c,
            Self::High => 0xe67e22,
            Self::Normal => 0x3498db,
            Self::Low => 0x95a5a6,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Urgent => "URGENT",
            Self::High => "HIGH",
            Self::Normal => "Normal",
            Self::Low => "Low",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NotificationStatus {
    Pending,
    Viewed,
    Responded,
    Dismissed,
    Expired,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum NotificationSource {
    AgentHook { agent_id: String, hook_type: String },
    AskService { request_id: Uuid },
    MonitorService { alert_type: String },
    System,
}

impl std::fmt::Display for NotificationSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AgentHook { agent_id, hook_type } => {
                write!(f, "Agent {agent_id} ({hook_type})")
            }
            Self::AskService { .. } => write!(f, "Ask service"),
            Self::MonitorService { alert_type } => write!(f, "Monitor ({alert_type})"),
            Self::System => write!(f, "System"),
        }
    }
}

#[derive(Debug, Deserialize)]
struct PaginatedResponse<T> {
    items: Vec<T>,
}

pub struct NotifyClient {
    base_url: String,
    http: reqwest::Client,
}

impl NotifyClient {
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.trim_end_matches('/').to_string(),
            http: reqwest::Client::new(),
        }
    }

    /// Fetch all currently actionable (pending/viewed, non-expired) notifications.
    pub async fn list_actionable(&self) -> Result<Vec<Notification>> {
        let url = format!("{}/notifications/actionable?limit=200", self.base_url);
        let resp = self.http.get(&url).send().await?.error_for_status()?;
        let page: PaginatedResponse<Notification> = resp.json().await?;
        Ok(page.items)
    }
}
