# Setup Guide

## Prerequisites

- Rust toolchain (stable)
- An agentd instance running locally or remotely with the orchestrator and notify services reachable
- A Discord account with permission to create applications

## 1. Create a Discord Application

1. Go to [discord.com/developers/applications](https://discord.com/developers/applications) and click **New Application**
2. Give it a name (e.g. `agentd`) and confirm

### Get the Application ID

On the **General Information** page, copy the **Application ID** — you will need this for `application_id` in `config.toml`.

### Create a Bot and get the token

1. In the left sidebar, click **Bot**
2. If no bot exists yet, click **Add Bot**
3. Click **Reset Token**, confirm, and copy the token — this is a secret; treat it like a password

> The token is only shown once. If you lose it, reset it again.

## 2. Invite the Bot to your Server

1. In the left sidebar, click **OAuth2 → URL Generator**
2. Under **Scopes**, check `bot` and `applications.commands`
3. Under **Bot Permissions**, check `Send Messages` and `Embed Links`
4. Copy the generated URL, open it in your browser, and select your server

## 3. Get Channel IDs

For each Discord channel you want the bot to post to:

1. In Discord, open **User Settings → Advanced** and enable **Developer Mode**
2. Right-click the channel and select **Copy Channel ID**

You will map these IDs to event types in `config.toml`.

## 4. Configure the Bot

Copy the example config and edit it:

```bash
cp config.toml.example config.toml
```

Fill in at minimum:

```toml
[discord]
token = "your-bot-token-here"
application_id = 1234567890123456789   # from General Information page

[agentd]
orchestrator_url = "http://localhost:7006"
notify_url = "http://localhost:7004"

[channels]
"notification.urgent" = 1234567890123456789   # paste your channel ID here
"notification.high"   = 1234567890123456789
default               = 1234567890123456789   # catch-all fallback
```

Set any event type's channel ID to `0` to disable posting for that type. See [Configuration Reference](configuration.md) for all available keys.

## 5. Build and Run

```bash
cargo build --release
./target/release/agentd-discord
```

Or during development:

```bash
cargo run
```

On first startup the bot registers slash commands globally with Discord. Global command propagation can take up to an hour — guild-scoped registration (if added later) is instant.

## 6. Verify

Once running you should see log output like:

```
INFO agentd_discord: Starting agentd-discord bot orchestrator=http://localhost:7006 notify=http://localhost:7004
INFO agentd_discord::stream: Orchestrator stream subscriber started url=ws://localhost:7006/stream
INFO agentd_discord::poller: Notification poller started (interval=30s)
INFO agentd_discord: Bot connected to Discord user=agentd#1234
INFO agentd_discord: Slash commands registered globally
INFO agentd_discord::stream: Connected to orchestrator stream
```

Test the slash commands in Discord — `/list-agents` should return a response once commands have propagated.

## Logging

Set `RUST_LOG` to control log verbosity:

```bash
RUST_LOG=agentd_discord=debug cargo run   # verbose bot logs
RUST_LOG=info cargo run                   # all crates at info level
```
