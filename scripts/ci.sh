#!/bin/sh
# Every CI gate. Run the same command locally: scripts/ci.sh
# Needs: cargo (1.97+ with clippy, rustfmt), cargo-mutants, cargo-kani, node with npm ci done and the e2e Chromium (npx @e2e-dev/web install chromium), java, ael, and TLA2TOOLS_JAR or spec/tla/tla2tools.jar.
# Runs every gate and exits 1 if any failed.
# With CI_LOG_DIR set, writes each gate's output to $CI_LOG_DIR/<gate>.log
# and one "<gate><TAB><exit code><TAB><seconds>" line per gate to $CI_LOG_DIR/status.tsv.
set -u
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

log=${CI_LOG_DIR:-}
[ -n "$log" ] && mkdir -p "$log" && : > "$log/status.tsv"
failed=0

step() {
  name=$1
  shift
  printf '\n== %s\n' "$name"
  start=$(date +%s)
  if [ -n "$log" ]; then
    ("$@") > "$log/$name.log" 2>&1
    code=$?
    cat "$log/$name.log"
    printf '%s\t%s\t%s\n' "$name" "$code" $(($(date +%s) - start)) >> "$log/status.tsv"
  else
    ("$@")
    code=$?
  fi
  [ "$code" -eq 0 ] || { printf '== %s failed (exit %s)\n' "$name" "$code"; failed=1; }
}

in_api() { cd api && "$@"; }
no_comments() {
  (in_api cargo run -q --locked -p plan-trip-lint -- .) &&
    npx --no-install oxlint -c lint/no-comments.oxlintrc.json --ignore-pattern 'src/api/**' src vite.config.ts oxlint.config.ts lint scripts/pr-evidence spec/tla tests e2e.config.ts
}

step no-comments no_comments
step rustfmt     in_api cargo fmt --check
step clippy      in_api cargo clippy --all-targets --locked -- -D warnings
step tests       in_api cargo test --locked
step mutants     in_api cargo mutants --no-shuffle --in-place
step kani        in_api cargo kani -p plan-trip-domain --output-format terse
step tla         spec/tla/check.sh "${TLA2TOOLS_JAR:-spec/tla/tla2tools.jar}"
step api         scripts/gen-api.sh --check
step spec        scripts/check-spec.sh
step e2e         npx --no-install e2e run
step ael         ael check --strict

exit "$failed"
