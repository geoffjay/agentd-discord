# Configuration Reference

Configuration is loaded from `config.toml` in the working directory. Any value can be overridden with an environment variable using the `AGENTD_DISCORD__` prefix and `__` as a section separator.

```
AGENTD_DISCORD__DISCORD__TOKEN=...
AGENTD_DISCORD__AGENTD__ORCHESTRATOR_URL=http://host:7006
AGENTD_DISCORD__POLLER__INTERVAL_SECS=60
```

---

## `[discord]`

| Key | Type | Required | Description |
|-----|------|----------|-------------|
| `token` | string | yes | Bot token from the Discord Developer Portal → Bot page |
| `application_id` | integer | yes | Application ID from the General Information page |

---

## `[agentd]`

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `orchestrator_url` | string | `http://localhost:7006` | Base URL for the agentd orchestrator service |
| `notify_url` | string | `http://localhost:7004` | Base URL for the agentd notify service |

Use production ports (7006, 7004) for a deployed agentd instance, or the dev ports (17006, 17004) when running `cargo run` directly.

---

## `[poller]`

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `interval_secs` | integer | `30` | How often to poll `/notifications/actionable` for new notifications |

Lower values mean faster delivery but more requests to the notify service.

---

## `[channels]`

Maps event type keys to Discord channel IDs (64-bit integers). Set a value to `0` to disable posting for that event type. The `default` key is a catch-all used when no specific key matches.

**Lookup order:** specific key → `default` → silent (if neither is set or both are 0)

### Notification keys

These fire when the agentd notify service has new actionable notifications.

| Key | Trigger | Embed color |
|-----|---------|-------------|
| `notification.urgent` | Urgent priority notifications | Red (`#e74c3c`) |
| `notification.high` | High priority notifications | Orange (`#e67e22`) |
| `notification.normal` | Normal priority notifications | Blue (`#3498db`) |
| `notification.low` | Low priority (informational) | Gray (`#95a5a6`) |

### Orchestrator stream event keys

These fire from the real-time WebSocket stream at `ws://<orchestrator>/stream`.

| Key | Trigger | Embed color |
|-----|---------|-------------|
| `event.agent_busy` | An agent started processing a prompt | Orange (`#f39c12`) |
| `event.agent_idle` | An agent finished and returned to idle | Green (`#2ecc71`) |
| `event.context_cleared` | An agent's conversation context was cleared | Purple (`#9b59b6`) |

### Special key

| Key | Description |
|-----|-------------|
| `default` | Receives any event type not explicitly mapped |

### Example

```toml
[channels]
# Urgent and high go to a dedicated alerts channel
"notification.urgent" = 1111111111111111111
"notification.high"   = 1111111111111111111

# Normal/low go to a quieter general channel
"notification.normal" = 2222222222222222222
"notification.low"    = 2222222222222222222

# Agent activity in its own channel
"event.agent_busy" = 3333333333333333333
"event.agent_idle" = 3333333333333333333

# Everything else (context_cleared, etc.)
default = 4444444444444444444
```

---

## Slash Commands

Commands are registered globally on startup and available in any channel the bot can see.

### `/list-agents [status]`

Lists agents managed by the agentd orchestrator.

| Parameter | Required | Description |
|-----------|----------|-------------|
| `status` | no | Filter by status: `running`, `stopped`, `failed`, `pending` |

Returns an embed showing each agent's name, status, activity (idle/busy), and model.

### `/get-agent <name_or_id>`

Shows details for a single agent.

| Parameter | Required | Description |
|-----------|----------|-------------|
| `name_or_id` | yes | Agent name (case-insensitive) or UUID |

Returns an embed with the agent's ID, status, activity, model, backend, working directory, and timestamps.
