use std::sync::Arc;

use chrono::{DateTime, Utc};
use serenity::{
    all::{CreateEmbed, CreateMessage},
    http::Http,
};
use tracing::{error, info, warn};
use uuid::Uuid;

use crate::{client::notify::Notification, state::AppState};

pub async fn run(state: Arc<AppState>, http: Arc<Http>) {
    let interval = tokio::time::Duration::from_secs(state.config.poller.interval_secs);
    // Track when we started - only post notifications created after this point.
    let mut last_posted_at: DateTime<Utc> = Utc::now();
    // Also track IDs we've already posted within the current session to handle
    // edge cases where created_at is equal to last_posted_at.
    let mut posted_ids: std::collections::HashSet<Uuid> = std::collections::HashSet::new();

    info!("Notification poller started (interval={}s)", state.config.poller.interval_secs);

    loop {
        tokio::time::sleep(interval).await;

        match state.notify.list_actionable().await {
            Ok(notifications) => {
                let new: Vec<Notification> = notifications
                    .into_iter()
                    .filter(|n| n.created_at > last_posted_at && !posted_ids.contains(&n.id))
                    .collect();

                for notification in new {
                    let key = notification.priority.config_key();
                    match state.config.channel_for(key) {
                        None => {
                            // Channel not configured or disabled for this priority.
                        }
                        Some(channel_id) => {
                            let embed = build_embed(&notification);
                            match channel_id
                                .send_message(&http, CreateMessage::new().embed(embed))
                                .await
                            {
                                Ok(_) => {
                                    info!(
                                        id = %notification.id,
                                        priority = ?notification.priority,
                                        "Posted notification to Discord"
                                    );
                                }
                                Err(e) => {
                                    error!(
                                        id = %notification.id,
                                        channel = %channel_id,
                                        "Failed to post notification: {e}"
                                    );
                                }
                            }
                            posted_ids.insert(notification.id);
                        }
                    }
                }

                last_posted_at = Utc::now();
            }
            Err(e) => {
                warn!("Failed to fetch notifications: {e}");
            }
        }
    }
}

fn build_embed(n: &Notification) -> CreateEmbed {
    let color = n.priority.color();
    let title = format!("[{}] {}", n.priority.label(), n.title);
    let source = n.source.to_string();
    let ts = n.created_at.format("%Y-%m-%d %H:%M:%S UTC").to_string();

    CreateEmbed::new()
        .title(title)
        .description(&n.message)
        .color(color)
        .field("Source", source, true)
        .field("Time", ts, true)
}
