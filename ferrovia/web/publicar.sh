#!/usr/bin/env bash
# Compila o jogo para a página em docs/. O GitHub Pages publica o que estiver na branch main.
set -euo pipefail
aqui=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
RUSTFLAGS="--remap-path-prefix=$HOME=~" cargo build --release --locked \
  --target wasm32-unknown-unknown --manifest-path "$aqui/Cargo.toml" --target-dir "$aqui/target"
cp "$aqui/target/wasm32-unknown-unknown/release/ferrovia_web.wasm" "$aqui/../../docs/jogo.wasm"
cp "$aqui/../install.sh" "$aqui/../../docs/install.sh"
