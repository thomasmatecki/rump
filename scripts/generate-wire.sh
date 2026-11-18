#!/usr/bin/env bash
# Regenerates src/core/wire/generated.rs from schema/command.fbs with flatc.
# With --check, writes nothing and fails if the committed file differs from
# what flatc generates, as CI runs it.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
target="$root/src/core/wire/generated.rs"

out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
flatc --rust -o "$out" "$root/schema/command.fbs"
# flatc names its output after the schema.
generated="$out/command_generated.rs"

if [ "${1:-}" = "--check" ]; then
  if ! diff -u "$target" "$generated"; then
    echo "src/core/wire/generated.rs is out of date with schema/command.fbs:" \
      "run scripts/generate-wire.sh and commit the result." >&2
    exit 1
  fi
  echo "src/core/wire/generated.rs matches schema/command.fbs"
else
  mv "$generated" "$target"
fi
