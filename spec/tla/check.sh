#!/bin/sh
# Model-checks OptimisticLock.tla with TLC. Usage: spec/tla/check.sh [path/to/tla2tools.jar]
set -eu
cd "$(dirname "$0")"
jar=${1:-${TLA2TOOLS_JAR:-tla2tools.jar}}
meta=$(mktemp -d)
trap 'rm -rf "$meta"' 0
java -XX:+UseParallelGC -cp "$jar" tlc2.TLC -workers auto -cleanup -metadir "$meta" OptimisticLock
