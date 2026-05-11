use serenity::all::CreateEmbed;
use uuid::Uuid;

use crate::{
    client::orchestrator::{ActivityState, AgentStatus},
    bot::{Context, Error},
};

/// List agents managed by agentd
#[poise::command(slash_command)]
pub async fn list_agents(
    ctx: Context<'_>,
    #[description = "Filter by status: running, stopped, failed, pending"] status: Option<String>,
) -> Result<(), Error> {
    ctx.defer().await?;

    let state = &ctx.data().state;
    let status_ref = status.as_deref();

    match state.orchestrator.list_agents(status_ref).await {
        Err(e) => {
            ctx.say(format!("Failed to fetch agents: {e}")).await?;
        }
        Ok((agents, total)) => {
            if agents.is_empty() {
                let msg = if let Some(s) = &status {
                    format!("No agents with status `{s}`.")
                } else {
                    "No agents found.".to_string()
                };
                ctx.say(msg).await?;
                return Ok(());
            }

            let mut lines = Vec::new();
            for agent in &agents {
                let activity = match agent.activity {
                    ActivityState::Busy => "busy",
                    ActivityState::Idle => "idle",
                };
                let status_icon = match agent.status {
                    AgentStatus::Running => "🟢",
                    AgentStatus::Pending => "🟡",
                    AgentStatus::Stopped => "⚫",
                    AgentStatus::Failed => "🔴",
                };
                let model = agent.config.model.as_deref().unwrap_or("default");
                lines.push(format!(
                    "{status_icon} **{}** — {}/{} — `{model}`",
                    agent.name, agent.status, activity
                ));
            }

            let description = lines.join("\n");
            let title = if total > agents.len() {
                format!("Agents ({} of {})", agents.len(), total)
            } else {
                format!("Agents ({})", total)
            };

            let embed = CreateEmbed::new()
                .title(title)
                .description(description)
                .color(0x3498dbu32);

            ctx.send(poise::CreateReply::default().embed(embed)).await?;
        }
    }

    Ok(())
}

/// Get details for a specific agent by name or ID
#[poise::command(slash_command)]
pub async fn get_agent(
    ctx: Context<'_>,
    #[description = "Agent name or UUID"] name_or_id: String,
) -> Result<(), Error> {
    ctx.defer().await?;

    let state = &ctx.data().state;

    let agent = if let Ok(id) = name_or_id.parse::<Uuid>() {
        state.orchestrator.get_agent(id).await
    } else {
        state.orchestrator.find_agent_by_name(&name_or_id).await
    };

    match agent {
        Err(e) => {
            ctx.say(format!("Agent not found: {e}")).await?;
        }
        Ok(agent) => {
            let status_icon = match agent.status {
                AgentStatus::Running => "🟢",
                AgentStatus::Pending => "🟡",
                AgentStatus::Stopped => "⚫",
                AgentStatus::Failed => "🔴",
            };
            let activity = match agent.activity {
                ActivityState::Busy => "busy",
                ActivityState::Idle => "idle",
            };
            let model = agent.config.model.as_deref().unwrap_or("default");
            let backend = agent.backend_type.as_deref().unwrap_or("tmux");
            let created = agent.created_at.format("%Y-%m-%d %H:%M UTC").to_string();
            let updated = agent.updated_at.format("%Y-%m-%d %H:%M UTC").to_string();

            let embed_color = match agent.status {
                AgentStatus::Running => 0x2ecc71u32,
                AgentStatus::Failed => 0xe74c3cu32,
                AgentStatus::Stopped => 0x95a5a6u32,
                AgentStatus::Pending => 0xf39c12u32,
            };

            let embed = CreateEmbed::new()
                .title(format!("{status_icon} {}", agent.name))
                .color(embed_color)
                .field("ID", agent.id.to_string(), false)
                .field("Status", format!("{} / {activity}", agent.status), true)
                .field("Model", model, true)
                .field("Backend", backend, true)
                .field("Working dir", &agent.config.working_dir, false)
                .field("Created", created, true)
                .field("Updated", updated, true);

            ctx.send(poise::CreateReply::default().embed(embed)).await?;
        }
    }

    Ok(())
}
