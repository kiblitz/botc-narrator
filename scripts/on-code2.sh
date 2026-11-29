#!/usr/bin/env bash
# Runs a build or test command for this worktree on code2. code1 serves every
# agent and refuses cargo/rustc, so Rust work goes here:
#
#   scripts/on-code2.sh cargo test --workspace
#   scripts/on-code2.sh sh scripts/check.sh
#
# Git-listed sources are mirrored into a per-worktree directory on code2 (the
# Cargo target dir persists there between runs). Never falls back to code1.
set -euo pipefail
(($#)) || { echo 'usage: scripts/on-code2.sh <command> [args...]' >&2; exit 2; }
root="$(git rev-parse --show-toplevel)"
host="${ON_CODE2_HOST:-code2}"
ssh=(ssh -oBatchMode=yes -oConnectTimeout=5 -oServerAliveInterval=15 -oServerAliveCountMax=4)
id="$(printf '%s' "$root" | sha256sum | cut -c1-64)"
base=".cache/symbiotia-agent-builds/$id"
if ! "${ssh[@]}" "$host" "mkdir -p ~/$base/src" 2>/dev/null; then
  echo "on-code2: $host unreachable; not running on code1" >&2
  exit 75
fi
# Git-listed files (data/ is tracked game data), minus build outputs and secrets.
git -C "$root" ls-files -z --cached --others --exclude-standard |
  grep -zv -E '(^|/)(target|node_modules|dist|__pycache__|test-results|playwright-report)(/|$)|^(production|deploy|tls|\.env|\.env\.local)(/|$)|\.(db|sqlite3?)(-wal|-shm|-journal)?$' |
  rsync -a --delete-missing-args --from0 --files-from=- -e "${ssh[*]}" "$root/" "$host:$base/src/"
command="$(printf '%q ' "$@")"
exec "${ssh[@]}" "$host" "cd ~/$base/src && CARGO_TARGET_DIR=~/$base/target exec $command"
