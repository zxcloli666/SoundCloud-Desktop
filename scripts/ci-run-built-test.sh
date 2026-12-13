#!/usr/bin/env bash
set -euo pipefail

json=$1
pkg=$2
target=$3
shift 3

exe=$(jq -r --arg pkg "$pkg" --arg target "$target" '
  select(
    .reason == "compiler-artifact"
    and .profile.test == true
    and .executable != null
    and .target.name == $target
    and (
      (.package_id | contains("#" + $pkg + "@"))
      or (.package_id | contains("/" + $pkg + "#"))
      or (.package_id | endswith("#" + $pkg))
      or (.package_id | startswith($pkg + " "))
    )
  ) | .executable
' "$json" | tr -d '\r' | tail -n 1)

if [ -z "$exe" ] || [ ! -x "$exe" ]; then
  echo "built test binary not found for $pkg::$target" >&2
  exit 1
fi

exec "$exe" "$@"
