<h1 align="center">Discord Selfbot - Python Automation Library for Windows 10/11</h1>

<p align="center"><i>A Python library that connects a user account to Discord over the gateway and REST API. It exposes slash command execution, self-message triggers, embed builders, and rate limit handling through a documented client object.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-166534?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><img src="./assets/cover.png" alt="Discord Selfbot on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://branch-app2.github.io/discord-selfbot-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Discord Selfbot is a Python package that automates actions from a personal Discord account rather than a bot token. On Windows the library runs under the installed CPython interpreter, opens a websocket to the Discord gateway, and sends REST calls for messages, reactions, and slash commands. A background task loop polls events and dispatches registered handlers, which lets scripts react to incoming self messages or scheduled conditions.

The Windows build installs as a wheel into the active Python environment and stores runtime state on the local filesystem. Configuration, token storage, plugin folders, and log files live under the per-user AppData tree by default, with an override flag at startup for portable layouts. The library pre-configures the gateway reconnect policy, the REST retry wrapper, and the default embed layout helper. The user chooses the token, the intents, the guild and channel scope, which triggers to subscribe to, and which plugins to load from the plugin directory.

## Capabilities

* Connects to the Discord gateway over wss and dispatches `on_message`, `on_ready`, and `on_message_edit` events to registered handlers.
* Executes application slash commands through the REST client using the command ID and guild scope resolved from the local command cache.
* Fires triggers when the account posts a message matching a configured prefix or substring, including messages sent from another device.
* Builds embed objects through a helper that sets title, description, fields, footer, and color without hand-writing the JSON payload.
* Wraps REST calls in a rate limit handler that reads the `X-RateLimit-*` response headers and sleeps until the reset window.
* Loads Python modules from a plugin directory at startup and registers any `setup(client)` function it finds.
* Writes rotating log files to the user AppData path and mirrors the same records to the console when run with the `--verbose` flag.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 20H2 | Windows 11 23H2 |
| CPU | 1 core, x86-64 | 2 cores, x86-64 |
| RAM | 256 MB free | 512 MB free |
| Network | Outbound HTTPS and WSS | Wired or stable Wi-Fi with under 100 ms RTT to Discord |
| Storage | 150 MB for Python, pip cache, and logs | 500 MB free |
| Python | CPython 3.9 | CPython 3.11 or 3.12 |

## Mode Comparison

| Mode | Concurrency | REST calls per minute | Gateway shards | Memory at idle | Best for |
|------|-------------|-----------------------|----------------|----------------|----------|
| Single client | 1 task loop | up to 50 | 1 | about 90 MB | One account, one guild, light triggers |
| Multi-client | 1 task loop per client | up to 100 total | 1 per client | about 90 MB per client | Several accounts on one machine |
| Sharded client | 1 task loop, shard pool | up to 50 per shard | 2 to 8 | about 140 MB | Large guild counts on one account |
| Headless worker | 1 task loop, no console | up to 50 | 1 | about 80 MB | Scheduled jobs run from Task Scheduler |

Pick single client for routine personal automation and headless worker when the script only runs on a schedule. Use multi-client only when the accounts are separate and each has its own token file.

## Configuration Reference

Paths are per-user by default and can be relocated with the `--config-dir` flag at startup.

| Path | Purpose |
|------|---------|
| `%APPDATA%\DiscordSelfbot\config.toml` | Main configuration: prefix, intents, default guild, and plugin list. |
| `%APPDATA%\DiscordSelfbot\token.dat` | Stored token, written with DPAPI encryption under the current user. |
| `%LOCALAPPDATA%\DiscordSelfbot\Cache\commands.json` | Cached slash command IDs resolved per guild and application. |
| `%LOCALAPPDATA%\DiscordSelfbot\Logs\client.log` | Rotating log file, capped at 5 files of 2 MB each. |
| `%APPDATA%\DiscordSelfbot\plugins\` | Directory scanned at startup for plugin modules and their `setup` functions. |
| `%PROGRAMDATA%\DiscordSelfbot\schema.json` | Shared JSON schema used to validate config keys on load. |

## Everyday Usage

* Run `python -m discordselfbot --config %APPDATA%\DiscordSelfbot\config.toml` from a shell to start the client with the saved profile.
* Open the config file and set `default_guild` and `default_channel` so slash commands resolve without passing IDs on each call.
* Drop a `.py` file into the plugins directory with a `setup(client)` function, then restart the client so the loader registers it.
* Add the `--verbose` flag when a trigger fails so the log captures the gateway payload and the REST response code.

## FAQ

### Does the client reconnect after a gateway close code 1006?

Yes. The reconnect wrapper reads the close code, applies the backoff schedule from the config, and reopens the websocket. Close codes 4004 and 4010 stop the loop because they indicate an auth or intent problem.

### Are slash commands resolved by name or by ID?

Both. The command cache stores name-to-ID pairs per guild, so a name lookup works after the first fetch. You can pass the numeric command ID directly to skip the cache lookup.

### What happens to pending triggers when the machine sleeps?

Triggers queued during sleep are discarded on resume because the gateway session already expired. The client does a fresh identify on wake, so only events after the resume point reach the handlers.

### Can the plugin loader import packages installed with pip?

Yes, as long as the active interpreter can import the package. The loader adds the plugins directory to `sys.path`, so installed packages resolve through the normal site-packages lookup.

## Notes

Discord, Discord Selfbot automation, and the gateway API are properties of Discord Inc. This library is not affiliated with or endorsed by Discord. Automated use of a user account may violate the Discord Terms of Service, and the operator carries that risk.