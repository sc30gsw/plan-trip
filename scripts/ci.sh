#!/bin/sh
# Every CI gate. Run the same command locally: scripts/ci.sh
# Needs: cargo (1.97+ with clippy, rustfmt), cargo-mutants, node with npm ci done, java, ael, and TLA2TOOLS_JAR or spec/tla/tla2tools.jar.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

step() { printf '\n== %s\n' "$1"; }

step "no comments";   (cd api && cargo run -q --locked -p plan-trip-lint -- .) && npx --no-install oxlint -c lint/no-comments.oxlintrc.json src vite.config.ts oxlint.config.ts lint
step "rustfmt";       (cd api && cargo fmt --check)
step "clippy";        (cd api && cargo clippy --all-targets --locked -- -D warnings)
step "tests";         (cd api && cargo test --locked)
step "mutants";       (cd api && cargo mutants --no-shuffle --in-place)
step "tla";           spec/tla/check.sh "${TLA2TOOLS_JAR:-spec/tla/tla2tools.jar}"
step "spec";          scripts/check-spec.sh
step "ael";           ael check --strict
