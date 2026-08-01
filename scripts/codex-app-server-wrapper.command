#!/bin/zsh

set -euo pipefail

repo_root="/Users/mike/Documents/个人diy/codex-deepseek-fork"
custom_app_server="$repo_root/codex-rs/target/dev-small/codex-app-server"
bundled_codex="/Applications/Codex.app/Contents/Resources/codex"

app_server_requested=false
custom_args=()
for arg in "$@"; do
  if [[ "$arg" == "app-server" ]]; then
    app_server_requested=true
    continue
  fi
  if [[ "$app_server_requested" == true && "$arg" == "--analytics-default-enabled" ]]; then
    continue
  fi
  custom_args+=("$arg")
done

if [[ "$app_server_requested" == true ]]; then
  exec "$custom_app_server" "${custom_args[@]}"
fi

exec "$bundled_codex" "$@"
