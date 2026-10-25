#!/usr/bin/env bash
set -euo pipefail

sudo chown -R vscode:vscode /home/vscode/.claude

sudo apt-get update
sudo apt-get install -y tig tmux ripgrep

ln -sf "$(dirname "$(realpath "$0")")/tmux.conf" ~/.tmux.conf
if [ ! -d ~/.tmux/plugins/tpm ]; then
  git clone --depth 1 https://github.com/tmux-plugins/tpm ~/.tmux/plugins/tpm
fi
~/.tmux/plugins/tpm/bin/install_plugins

rustup component add rustfmt clippy
