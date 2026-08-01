#!/bin/zsh

set -euo pipefail

keychain_service="codex-deepseek-api-key"
repo_root="/Users/mike/Documents/个人diy/codex-deepseek-fork"
cli_path="$repo_root/scripts/codex-app-server-wrapper.command"

if [[ -z "${DEEPSEEK_API_KEY:-}" ]]; then
  DEEPSEEK_API_KEY="$(security find-generic-password -a "$USER" -s "$keychain_service" -w 2>/dev/null || true)"
fi

if [[ -z "${DEEPSEEK_API_KEY:-}" ]]; then
  print -u2 "DeepSeek API key unavailable. Add it to Keychain service: $keychain_service"
  exit 1
fi

launchctl setenv DEEPSEEK_API_KEY "$DEEPSEEK_API_KEY"
launchctl setenv CODEX_CLI_PATH "$cli_path"
launchctl setenv CODEX_APP_SERVER_FORCE_CLI 1

print "codex deepseek env set (DEEPSEEK_API_KEY from Keychain, CODEX_CLI_PATH=$cli_path)"
