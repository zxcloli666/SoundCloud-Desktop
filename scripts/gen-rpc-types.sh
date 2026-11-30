#!/bin/sh
set -e
root=$(cd "$(dirname "$0")/.." && pwd)
SC_TS_OUT="$root/ui/src/core/gen" cargo test -p scd-host --test export_ts --quiet
