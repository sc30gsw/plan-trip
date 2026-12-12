#!/bin/sh
# Every CI gate. Run the same command locally: scripts/ci.sh
# Needs: cargo (1.97+ with clippy, rustfmt), cargo-mutants, java, ael, and TLA2TOOLS_JAR or spec/tla/tla2tools.jar.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

step() { printf '\n== %s\n' "$1"; }

step "rustfmt";       (cd api && cargo fmt --check)
step "clippy";        (cd api && cargo clippy --all-targets --locked -- -D warnings)
step "tests";         (cd api && cargo test --locked)
step "mutants";       (cd api && cargo mutants --no-shuffle --in-place)
step "tla";           spec/tla/check.sh "${TLA2TOOLS_JAR:-spec/tla/tla2tools.jar}"
step "spec freshness"; scripts/gen-spec.sh --check
step "ael";           ael check --strict
