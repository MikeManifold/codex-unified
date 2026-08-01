#!/bin/zsh

set -euo pipefail

repo_root="/Users/mike/Documents/个人diy/codex-deepseek-fork"
codex_rs="$repo_root/codex-rs"
profile="dev-small"
codex_exec="$codex_rs/target/$profile/codex-exec"
fixture_home="$repo_root/scripts/dev-home"
keychain_service="codex-deepseek-api-key"
test_prompt="${1:-Use the agents spawn_agent tool exactly once with agent_type deepseek_reviewer and fork_turns none. Give the child this exact task: Reply with exactly DEEPSEEK_CHILD_PLAINTEXT_OK and nothing else. Wait for it, then return the child's exact reply and nothing else.}"

cd "$codex_rs"
cargo build --profile "$profile" -p codex-exec --bin codex-exec

test_home="$(mktemp -d /private/tmp/codex-deepseek-dev.XXXXXX)"
trap 'rm -rf "$test_home"' EXIT

mkdir -p "$test_home/agents"
cp "$fixture_home/config.toml" "$test_home/config.toml"
cp "$fixture_home/agents/deepseek-reviewer.toml" "$test_home/agents/deepseek-reviewer.toml"
if [[ -f "$HOME/.codex/auth.json" ]]; then
  ln -s "$HOME/.codex/auth.json" "$test_home/auth.json"
fi

if [[ -z "${DEEPSEEK_API_KEY:-}" ]]; then
  DEEPSEEK_API_KEY="$(security find-generic-password -a "$USER" -s "$keychain_service" -w 2>/dev/null || true)"
fi
if [[ -z "${DEEPSEEK_API_KEY:-}" ]]; then
  print -u2 "DeepSeek API key is unavailable."
  exit 1
fi

export CODEX_HOME="$test_home"
export DEEPSEEK_API_KEY

"$codex_exec" --skip-git-repo-check --json "$test_prompt"
