#!/bin/zsh

set -euo pipefail

state_file="$HOME/.codex/.codex-global-state.json"

if pgrep -f "/Applications/Codex.app/Contents/MacOS/ChatGPT" >/dev/null 2>&1; then
  print -u2 "Codex 还在运行。请先完全退出 Codex，再运行本脚本。"
  exit 1
fi

python3 - "$state_file" <<'EOF'
import json
import os
import sys
import tempfile

path = sys.argv[1]
with open(path, encoding="utf-8") as fh:
    state = json.load(fh)

atoms = state.setdefault("electron-persisted-atom-state", {})
before = atoms.get("enabled-reasoning-efforts")
atoms["enabled-reasoning-efforts"] = ["low", "medium", "high", "xhigh", "max", "ultra"]

fd, tmp = tempfile.mkstemp(dir=os.path.dirname(path), prefix=".codex-global-state.json.tmp-")
with os.fdopen(fd, "w", encoding="utf-8") as fh:
    json.dump(state, fh, indent=2, ensure_ascii=False)
os.replace(tmp, path)

print("enabled-reasoning-efforts:", before, "->", atoms["enabled-reasoning-efforts"])
EOF
