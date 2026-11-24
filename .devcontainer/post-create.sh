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
