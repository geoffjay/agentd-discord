mod bot;
mod client;
mod commands;
mod config;
mod poller;
mod state;
mod stream;

use anyhow::Result;
use serenity::all::{ApplicationId, GatewayIntents};
use tracing::info;

use bot::Data;
use state::AppState;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "agentd_discord=info".into()),
        )
        .init();

    let config = config::Config::load()?;

    info!(
        orchestrator = %config.agentd.orchestrator_url,
        notify = %config.agentd.notify_url,
        "Starting agentd-discord bot"
    );

    let token = config.discord.token.clone();
    let application_id = ApplicationId::new(config.discord.application_id);

    let state = AppState::new(config);

    let framework = {
        let state = state.clone();
        poise::Framework::builder()
            .options(poise::FrameworkOptions {
                commands: vec![commands::list_agents(), commands::get_agent()],
                ..Default::default()
            })
            .setup(move |ctx, ready, framework| {
                let state = state.clone();
                Box::pin(async move {
                    info!(user = %ready.user.name, "Bot connected to Discord");
                    poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                    info!("Slash commands registered globally");
                    Ok(Data { state })
                })
            })
            .build()
    };

    let intents = GatewayIntents::non_privileged();

    let mut client = serenity::Client::builder(&token, intents)
        .application_id(application_id)
        .framework(framework)
        .await?;

    let http = client.http.clone();

    tokio::spawn(poller::run(state.clone(), http.clone()));
    tokio::spawn(stream::run(state.clone(), http.clone()));

    info!("Bot starting...");
    client.start().await?;

    Ok(())
}
