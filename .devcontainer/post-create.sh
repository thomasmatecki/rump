#!/usr/bin/env bash
set -euo pipefail

sudo chown -R vscode:vscode /home/vscode/.claude
# The claude-code feature installs as root; let Claude Code update itself.
sudo chown -R vscode:nvm "$(npm root -g)/@anthropic-ai"

sudo apt-get update
sudo apt-get install -y tig tmux ripgrep valgrind

ln -sf "$(dirname "$(realpath "$0")")/tmux.conf" ~/.tmux.conf
if [ ! -d ~/.tmux/plugins/tpm ]; then
  git clone --depth 1 https://github.com/tmux-plugins/tpm ~/.tmux/plugins/tpm
fi
~/.tmux/plugins/tpm/bin/install_plugins

rustup component add rustfmt clippy

# The FlatBuffers schema compiler, for the wire format in `schema/`.
bash "$(dirname "$(realpath "$0")")/install-flatc.sh"

# `cargo bench --bench instructions` needs the runner of the same version as
# the gungraun crate in Cargo.lock.
cargo install gungraun-runner --version "$(cargo metadata --format-version=1 --locked | jq -r '.packages[] | select(.name == "gungraun") | .version')"

# Reruns a cargo command when a source file changes, e.g.
# `cargo watch -x 'clippy --all-targets' -x test`. Pinned, like the tools
# above, so every container gets the same one.
cargo install cargo-watch --version 8.5.3 --locked
# Runs the recipes in `justfile`, e.g. `just watch` or `just profile`.
cargo install just --version 1.40.0 --locked

# uv runs the Python scripts in scripts/ with what pyproject.toml lists,
# e.g. `uv run scripts/gen-openrtb.py`. Its release binary, pinned like the
# tools above and checked against its sha256.
uv_version=0.13.7
case "$(uname -m)" in
  x86_64) uv_target=x86_64-unknown-linux-gnu
    uv_sha256=c5221ff41b7892bfc223543883600125f6a47fe845093e0f5bdff4f359196d83 ;;
  aarch64) uv_target=aarch64-unknown-linux-gnu
    uv_sha256=71279f8d3c67241e807b9d8db872d1bf541579fb9f08b7d1eb1682196d1e57dc ;;
esac
uv_tar=$(mktemp)
curl -fsSL -o "$uv_tar" \
  "https://github.com/astral-sh/uv/releases/download/$uv_version/uv-$uv_target.tar.gz"
echo "$uv_sha256  $uv_tar" | sha256sum -c -
sudo tar -xzf "$uv_tar" -C /usr/local/bin --strip-components=1 \
  "uv-$uv_target/uv" "uv-$uv_target/uvx"
rm "$uv_tar"
uv sync
