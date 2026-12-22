#!/usr/bin/env bash
# Monta o pacote de instalação em ferrovia/dist, com a soma SHA-256 ao lado.
set -euo pipefail
aqui=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
nome=cpu-express-linux-x86_64
# O caminho da pasta de quem compila não vai dentro do programa.
RUSTFLAGS="--remap-path-prefix=$HOME=~" cargo build --release --locked \
  --manifest-path "$aqui/Cargo.toml" --target-dir "$aqui/target/pacote"
rm -rf -- "${aqui:?}/dist"
mkdir -p "$aqui/dist/$nome"
install -m755 "$aqui/target/pacote/release/ferrovia" "$aqui/install.sh" "$aqui/dist/$nome/"
install -m644 "$aqui/assets/icone.png" "$aqui/../LICENSE" "$aqui/../README.md" "$aqui/../TERCEIROS.md" "$aqui/dist/$nome/"
cd "$aqui/dist"
tar --owner=0 --group=0 --numeric-owner -czf "$nome.tar.gz" "$nome"
sha256sum "$nome.tar.gz" >"$nome.tar.gz.sha256"
cat "$nome.tar.gz.sha256"
