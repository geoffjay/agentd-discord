use std::{sync::Arc, time::Duration};

use futures_util::StreamExt;
use serenity::{
    all::{CreateEmbed, CreateMessage},
    http::Http,
};
use tokio_tungstenite::connect_async;
use tracing::{error, info, warn};

use crate::state::AppState;

const RECONNECT_BASE_MS: u64 = 1_000;
const RECONNECT_MAX_MS: u64 = 60_000;

pub async fn run(state: Arc<AppState>, http: Arc<Http>) {
    let url = state.orchestrator.stream_url();
    let mut backoff_ms = RECONNECT_BASE_MS;

    info!(%url, "Orchestrator stream subscriber started");

    loop {
        match connect_async(&url).await {
            Ok((ws_stream, _)) => {
                info!("Connected to orchestrator stream");
                backoff_ms = RECONNECT_BASE_MS;
                handle_stream(ws_stream, &state, &http).await;
                warn!("Orchestrator stream disconnected, reconnecting...");
            }
            Err(e) => {
                warn!("Failed to connect to orchestrator stream: {e}, retrying in {backoff_ms}ms");
            }
        }

        tokio::time::sleep(Duration::from_millis(backoff_ms)).await;
        backoff_ms = (backoff_ms * 2).min(RECONNECT_MAX_MS);
    }
}

async fn handle_stream(
    ws_stream: tokio_tungstenite::WebSocketStream<
        tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>,
    >,
    state: &Arc<AppState>,
    http: &Arc<Http>,
) {
    let (_, mut read) = ws_stream.split();

    while let Some(msg) = read.next().await {
        match msg {
            Ok(tokio_tungstenite::tungstenite::Message::Text(text)) => {
                if let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) {
                    handle_event(&value, state, http).await;
                }
            }
            Ok(tokio_tungstenite::tungstenite::Message::Close(_)) => {
                info!("Orchestrator stream sent close frame");
                break;
            }
            Ok(_) => {}
            Err(e) => {
                error!("Orchestrator stream error: {e}");
                break;
            }
        }
    }
}

async fn handle_event(value: &serde_json::Value, state: &Arc<AppState>, http: &Arc<Http>) {
    let event_type = match value.get("type").and_then(|t| t.as_str()) {
        Some(t) => t,
        None => return,
    };

    // Only forward state-change events; ignore high-frequency output/thinking/tool_use.
    match event_type {
        "agent:activity_changed" => {
            let activity = value.get("activity").and_then(|a| a.as_str()).unwrap_or("unknown");
            let agent_id = value.get("agent_id").and_then(|a| a.as_str()).unwrap_or("unknown");

            let (config_key, embed) = match activity {
                "busy" => (
                    "event.agent_busy",
                    CreateEmbed::new()
                        .title("Agent started")
                        .description(format!("Agent `{agent_id}` is now processing a prompt."))
                        .color(0xf39c12u32),
                ),
                "idle" => (
                    "event.agent_idle",
                    CreateEmbed::new()
                        .title("Agent finished")
                        .description(format!("Agent `{agent_id}` returned to idle."))
                        .color(0x2ecc71u32),
                ),
                _ => return,
            };

            if let Some(channel_id) = state.config.channel_for(config_key) {
                if let Err(e) = channel_id
                    .send_message(http, CreateMessage::new().embed(embed))
                    .await
                {
                    error!(%channel_id, "Failed to post stream event: {e}");
                }
            }
        }

        "agent:context_cleared" => {
            let agent_id = value.get("agent_id").and_then(|a| a.as_str()).unwrap_or("unknown");
            let embed = CreateEmbed::new()
                .title("Context cleared")
                .description(format!("Agent `{agent_id}` context was cleared."))
                .color(0x9b59b6u32);

            // Route context_cleared to either a specific key or default.
            if let Some(channel_id) = state.config.channel_for("event.context_cleared") {
                if let Err(e) = channel_id
                    .send_message(http, CreateMessage::new().embed(embed))
                    .await
                {
                    error!(%channel_id, "Failed to post context_cleared event: {e}");
                }
            }
        }

        // All other events (output, tool_use, thinking, usage_update) are intentionally
        // dropped to avoid flooding channels.
        _ => {}
    }
}
