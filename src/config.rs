use std::collections::HashMap;

use anyhow::Result;
use serde::Deserialize;
use serenity::model::id::ChannelId;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub discord: DiscordConfig,
    pub agentd: AgentdConfig,
    #[serde(default)]
    pub poller: PollerConfig,
    #[serde(default)]
    pub channels: HashMap<String, u64>,
}

#[derive(Debug, Deserialize)]
pub struct DiscordConfig {
    pub token: String,
    pub application_id: u64,
}

#[derive(Debug, Deserialize)]
pub struct AgentdConfig {
    #[serde(default = "default_orchestrator_url")]
    pub orchestrator_url: String,
    #[serde(default = "default_notify_url")]
    pub notify_url: String,
}

#[derive(Debug, Deserialize)]
pub struct PollerConfig {
    #[serde(default = "default_interval_secs")]
    pub interval_secs: u64,
}

impl Default for PollerConfig {
    fn default() -> Self {
        Self { interval_secs: default_interval_secs() }
    }
}

fn default_orchestrator_url() -> String {
    "http://localhost:7006".to_string()
}

fn default_notify_url() -> String {
    "http://localhost:7004".to_string()
}

fn default_interval_secs() -> u64 {
    30
}

impl Config {
    pub fn load() -> Result<Self> {
        let cfg = config::Config::builder()
            .add_source(config::File::with_name("config").required(false))
            .add_source(
                config::Environment::with_prefix("AGENTD_DISCORD")
                    .separator("__")
                    .try_parsing(true),
            )
            .build()?
            .try_deserialize::<Config>()?;
        Ok(cfg)
    }

    /// Look up a Discord channel ID for the given event key.
    /// Falls back to `default` if the specific key has no mapping.
    /// Returns `None` if neither the key nor `default` is configured, or if the
    /// configured value is 0 (disabled).
    pub fn channel_for(&self, key: &str) -> Option<ChannelId> {
        let id = self
            .channels
            .get(key)
            .or_else(|| self.channels.get("default"))
            .copied()
            .unwrap_or(0);
        if id == 0 { None } else { Some(ChannelId::new(id)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_for_returns_none_when_zero() {
        let mut channels = HashMap::new();
        channels.insert("notification.urgent".to_string(), 0u64);
        let config = Config {
            discord: DiscordConfig { token: "Bot x".to_string(), application_id: 1 },
            agentd: AgentdConfig {
                orchestrator_url: default_orchestrator_url(),
                notify_url: default_notify_url(),
            },
            poller: PollerConfig::default(),
            channels,
        };
        assert!(config.channel_for("notification.urgent").is_none());
    }

    #[test]
    fn channel_for_falls_back_to_default() {
        let mut channels = HashMap::new();
        channels.insert("default".to_string(), 999u64);
        let config = Config {
            discord: DiscordConfig { token: "Bot x".to_string(), application_id: 1 },
            agentd: AgentdConfig {
                orchestrator_url: default_orchestrator_url(),
                notify_url: default_notify_url(),
            },
            poller: PollerConfig::default(),
            channels,
        };
        assert_eq!(config.channel_for("notification.urgent"), Some(ChannelId::new(999)));
    }

    #[test]
    fn channel_for_prefers_specific_key_over_default() {
        let mut channels = HashMap::new();
        channels.insert("notification.urgent".to_string(), 111u64);
        channels.insert("default".to_string(), 999u64);
        let config = Config {
            discord: DiscordConfig { token: "Bot x".to_string(), application_id: 1 },
            agentd: AgentdConfig {
                orchestrator_url: default_orchestrator_url(),
                notify_url: default_notify_url(),
            },
            poller: PollerConfig::default(),
            channels,
        };
        assert_eq!(config.channel_for("notification.urgent"), Some(ChannelId::new(111)));
    }
}
