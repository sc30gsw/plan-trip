#!/bin/sh
# Builds docs/spec.md from behavior IDs in the executable specification.
# Usage: scripts/gen-spec.sh            writes docs/spec.md
#        scripts/gen-spec.sh --check    fails when docs/spec.md is stale
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
rust="$root/api/domain/src/spec.rs $root/api/server/src/spec.rs"
tla="$root/spec/tla/OptimisticLock.tla"
out="$root/docs/spec.md"

render() {
  printf '%s\n\n' '# 仕様書'
  printf '%s\n' '`scripts/gen-spec.sh` が生成する。手で編集しない。各行の ID は、合否を返す検査1つに対応する。'
  printf '\n%s\n\n' '## 振る舞い（B）とプロパティ（P）'
  printf '%s\n%s\n' '| ID | 振る舞い | 検査 |' '| --- | --- | --- |'
  awk '
    match($0, /\/\/\/ [BP]-[0-9]+: /) { line = substr($0, RSTART + 4); id = substr(line, 1, index(line, ":") - 1); text = substr(line, index(line, ":") + 2); next }
    id != "" && match($0, /fn [a-z0-9_]+/) { printf "| %s | %s | `cargo test %s` |\n", id, text, substr($0, RSTART + 3, RLENGTH - 3); id = "" }
  ' $rust
  printf '\n%s\n\n' '## 形式検証（F）'
  printf '%s\n%s\n' '| ID | 不変条件 | 検査 |' '| --- | --- | --- |'
  awk '
    match($0, /^\\\* F-[0-9]+: /) { line = substr($0, 4); id = substr(line, 1, index(line, ":") - 1); text = substr(line, index(line, ":") + 2); next }
    id != "" && match($0, /^[A-Za-z]+ ==/) { printf "| %s | %s | `spec/tla/check.sh` の `%s` |\n", id, text, substr($0, 1, index($0, " ") - 1); id = "" }
  ' "$tla"
}

if [ "${1:-}" = "--check" ]; then
  render | diff -u "$out" - || { echo "docs/spec.md is stale. Run scripts/gen-spec.sh." >&2; exit 1; }
else
  render > "$out"
fi
