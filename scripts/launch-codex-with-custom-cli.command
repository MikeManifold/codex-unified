#!/bin/zsh

set -euo pipefail

repo_root="/Users/mike/Documents/个人diy/codex-deepseek-fork"
codex_cli="$repo_root/scripts/codex-app-server-wrapper.command"
codex_app_executable="/Applications/Codex.app/Contents/MacOS/ChatGPT"
keychain_service="codex-deepseek-api-key"

if [[ ! -x "$codex_cli" ]]; then
  print -u2 "Custom Codex CLI is missing or not executable: $codex_cli"
  exit 1
fi

if [[ ! -x "$codex_app_executable" ]]; then
  print -u2 "Codex Desktop executable was not found: $codex_app_executable"
  exit 1
fi

if pgrep -f "$codex_app_executable" >/dev/null 2>&1; then
  print -u2 "Codex Desktop is already running. Quit it completely, then run this launcher again."
  exit 1
fi

if [[ -z "${DEEPSEEK_API_KEY:-}" ]]; then
  DEEPSEEK_API_KEY="$(security find-generic-password -a "$USER" -s "$keychain_service" -w 2>/dev/null || true)"
fi

if [[ -z "${DEEPSEEK_API_KEY:-}" ]]; then
  print -u2 "DeepSeek API key is unavailable. Set DEEPSEEK_API_KEY or add it to Keychain service: $keychain_service"
  exit 1
fi

export DEEPSEEK_API_KEY
export CODEX_CLI_PATH="$codex_cli"
export CODEX_APP_SERVER_FORCE_CLI=1

exec "$codex_app_executable"
