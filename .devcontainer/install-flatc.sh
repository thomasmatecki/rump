#!/usr/bin/env bash
# Builds and installs `flatc`, the FlatBuffers schema compiler, at the same
# version as the `flatbuffers` crate in Cargo.lock, so generated code matches
# its runtime. Upstream ships Linux binaries for x86-64 only, so this builds
# from source, which works on ARM64 too. Does nothing if that version is
# already installed. Used by the devcontainer and by CI.
set -euo pipefail

VERSION="${FLATC_VERSION:-$(cargo metadata --format-version=1 --locked |
  jq -r '.packages[] | select(.name == "flatbuffers") | .version')}"

if command -v flatc >/dev/null && [ "$(flatc --version)" = "flatc version $VERSION" ]; then
  echo "flatc $VERSION already installed"
  exit 0
fi

sudo apt-get install -y cmake

src="$(mktemp -d)"
trap 'rm -rf "$src"' EXIT
git clone --quiet --depth 1 --branch "v$VERSION" \
  https://github.com/google/flatbuffers.git "$src"
cmake -S "$src" -B "$src/build" -G "Unix Makefiles" \
  -DCMAKE_BUILD_TYPE=Release \
  -DFLATBUFFERS_BUILD_TESTS=OFF \
  -DFLATBUFFERS_BUILD_FLATHASH=OFF \
  -DFLATBUFFERS_BUILD_FLATLIB=OFF
cmake --build "$src/build" --target flatc -j "$(nproc)"
sudo install -m 0755 "$src/build/flatc" /usr/local/bin/flatc
flatc --version
