# agentd-discord

A Discord bot that bridges [agentd](https://github.com/geoff/agentd) to Discord channels. It delivers agentd notifications and agent lifecycle events as Discord messages, and exposes read-only slash commands for inspecting agents.

## Features

- **Notification relay** — polls the agentd notify service and posts new notifications as color-coded embeds
- **Orchestrator stream** — subscribes to the agentd WebSocket stream and posts agent state changes (busy/idle, context cleared)
- **Slash commands** — `/list-agents` and `/get-agent` for read-only agent inspection from any channel
- **Config-driven channel routing** — map each event type to a specific Discord channel ID; set to `0` to silence

## Architecture

agentd-discord is a standalone Rust binary that talks to agentd services over their existing HTTP/WebSocket APIs. It does not run inside the agentd workspace — it is an external consumer.

```
Discord Gateway ←→ agentd-discord ←→ agentd notify  (HTTP, port 7004)
                                   ←→ agentd orchestrator (HTTP + WS, port 7006)
```

Two background tasks run alongside the Discord gateway connection:

| Task | Mechanism | Source |
|------|-----------|--------|
| Notification poller | HTTP poll every N seconds | `GET /notifications/actionable` |
| Orchestrator stream | WebSocket, auto-reconnecting | `ws://host:7006/stream` |

## Documentation

- [Setup Guide](setup.md) — create a Discord application, configure the bot, and run it
- [Configuration Reference](configuration.md) — all config keys and environment variable overrides
