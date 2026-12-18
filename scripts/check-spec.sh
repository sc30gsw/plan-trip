#!/bin/sh
# Fails when docs/spec.md and its checks disagree: every B/P row names an existing
# spec.rs test with the same ID, every F row names a TLC invariant, every K row
# names a Kani harness in proofs.rs with the same ID, and every ID-named test,
# invariant or harness has a row.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
rust="$root/api/domain/src/spec.rs"
proofs="$root/api/domain/src/proofs.rs"
tla="$root/spec/tla/OptimisticLock.tla"
cfg="$root/spec/tla/OptimisticLock.cfg"
doc="$root/docs/spec.md"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' 0

sed -n 's/^| \([BP]-[0-9]*\) | .* | `cargo test \([a-z0-9_]*\)` |$/\1 \2/p' "$doc" > "$tmp/bp"
sed -n 's/^| \(K-[0-9]*\) | .* | `cargo kani --harness \([a-z0-9_]*\)` |$/\1 \2/p' "$doc" > "$tmp/k"
grep -oE '^fn k[0-9]+_[a-z0-9_]+' "$proofs" | sed 's/^fn //' | sort > "$tmp/harnesses"
sed -n 's/^| \(F-[0-9]*\) | .* | `spec\/tla\/check.sh` の `\([A-Za-z]*\)` |$/\1 \2/p' "$doc" > "$tmp/f"
grep -oE '^\s*fn [bp][0-9]+_[a-z0-9_]+' "$rust" | sed 's/^ *fn //' | sort > "$tmp/tests"
sed -n '/^INVARIANTS/,$p' "$cfg" | tail -n +2 | tr -d ' ' | grep -v '^TypeOK$' | sort > "$tmp/invariants"

fail=0
err() { echo "docs/spec.md: $1" >&2; fail=1; }

cut -d' ' -f1 "$tmp/bp" "$tmp/f" "$tmp/k" | sort | uniq -d | while read -r id; do echo "docs/spec.md: duplicate $id" >&2; done
[ -z "$(cut -d' ' -f1 "$tmp/bp" "$tmp/f" "$tmp/k" | sort | uniq -d)" ] || fail=1

while read -r id name; do
  prefix=$(echo "$id" | tr 'BP' 'bp' | tr -d '-')
  case $name in "${prefix}_"*) ;; *) err "$id names $name, which does not start with ${prefix}_" ;; esac
  grep -qx "$name" "$tmp/tests" || err "$id names $name, which is not a test in api/domain/src/spec.rs"
done < "$tmp/bp"

while read -r name; do
  grep -q " $name\$" "$tmp/bp" || err "test $name has no row"
done < "$tmp/tests"

while read -r id op; do
  grep -q "^$op ==" "$tla" || err "$id names $op, which is not defined in spec/tla/OptimisticLock.tla"
  grep -qx "$op" "$tmp/invariants" || err "$id names $op, which TLC does not check"
done < "$tmp/f"

while read -r op; do
  grep -q " $op\$" "$tmp/f" || err "invariant $op has no row"
done < "$tmp/invariants"

while read -r id name; do
  prefix=$(echo "$id" | tr 'K' 'k' | tr -d '-')
  case $name in "${prefix}_"*) ;; *) err "$id names $name, which does not start with ${prefix}_" ;; esac
  grep -qx "$name" "$tmp/harnesses" || err "$id names $name, which is not a harness in api/domain/src/proofs.rs"
done < "$tmp/k"

while read -r name; do
  grep -q " $name\$" "$tmp/k" || err "harness $name has no row"
done < "$tmp/harnesses"

[ -s "$tmp/bp" ] || err "no B/P rows"
[ -s "$tmp/f" ] || err "no F rows"
[ -s "$tmp/k" ] || err "no K rows"
exit $fail
