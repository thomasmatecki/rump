#!/usr/bin/env bash
# Checks that schema/wire.fbs is a compatible evolution of the version at a
# git ref (default origin/main), so peers built from either can still read
# each other's messages: fields and union members only added at the end,
# none removed, reordered or retyped. Uses `flatc --conform`. Passes if the
# ref has no schema/wire.fbs yet.
set -euo pipefail

base_ref="${1:-origin/main}"
root="$(cd "$(dirname "$0")/.." && pwd)"

base="$(mktemp -d)"
trap 'rm -rf "$base"' EXIT
if ! git -C "$root" show "$base_ref:schema/wire.fbs" >"$base/wire.fbs" 2>/dev/null; then
  echo "$base_ref has no schema/wire.fbs: nothing to conform to"
  exit 0
fi

# flatc writes nothing when only checking conformance.
if ! (cd "$base" && flatc --conform wire.fbs "$root/schema/wire.fbs"); then
  echo "schema/wire.fbs breaks compatibility with $base_ref:" \
    "add, don't remove, reorder or retype (see the comment at its top)." >&2
  exit 1
fi
echo "schema/wire.fbs conforms to $base_ref"
