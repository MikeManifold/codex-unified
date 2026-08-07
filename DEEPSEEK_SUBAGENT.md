# Codex Desktop with a DeepSeek subagent

This fork keeps Codex Desktop and its OpenAI primary model intact. It replaces only the local CLI/app-server process by setting `CODEX_CLI_PATH` and `CODEX_APP_SERVER_FORCE_CLI` when Desktop starts.

The source is based on the same CLI release bundled with Codex Desktop `26.727.51351`: `rust-v0.146.0-alpha.9.2`.

## Fast development loop

Run `scripts/test-deepseek-subagent-dev.command`. It builds the smaller `codex-exec` binary with the `dev-small` profile incrementally and starts it with a temporary, MCP-free `CODEX_HOME`. This avoids both full-CLI Release ThinLTO and repeated access to the macOS `Codex MCP Credentials` keychain item. The temporary home is deleted after each run.

## Launch

1. Quit Codex Desktop completely.
2. Run `scripts/launch-codex-with-custom-cli.command`.

The launcher reads `DEEPSEEK_API_KEY` from its current environment first. If it is absent, it reads the macOS Keychain generic-password service `codex-deepseek-api-key` for the current user.

## Roll back

Quit Codex Desktop and start it normally from `/Applications`. The application bundle is never modified, so its code signature and built-in CLI remain untouched.

For the fork-level change descriptions (what/why/files), see the README
["Changes in this fork"](README.md#changes-in-this-fork) section; this file
only covers the technical setup details above.
