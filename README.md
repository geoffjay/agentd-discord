# agentd-discord

A Discord bot that bridges [agentd](https://github.com/geoff/agentd) to Discord channels — relaying notifications and agent lifecycle events as embeds, with slash commands for read-only agent inspection.

## Quick Start

```bash
cp config.toml.example config.toml
# edit config.toml with your bot token, application ID, and channel IDs
cargo run --release
```

See the [Setup Guide](docs/setup.md) for creating a Discord application, getting a bot token, and configuring channel routing.

## Documentation

- [Overview & Architecture](docs/index.md)
- [Setup Guide](docs/setup.md)
- [Configuration Reference](docs/configuration.md)

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE) at your option.
