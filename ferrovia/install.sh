#!/usr/bin/env bash
# Instala o CPU Express só para o seu usuário, sem sudo.
#   ./install.sh             baixa a última versão (ou usa a que veio neste pacote) e instala
#   ./install.sh --iniciar   também abre o trem junto com a sessão do Hyprland
#   ./install.sh --compilar  compila o código desta pasta em vez de baixar
#   ./install.sh --remover   desfaz tudo; o progresso salvo fica
set -euo pipefail

main() {
  local repo=https://github.com/pedropasinn/cpu-express
  local pacote=cpu-express-linux-x86_64.tar.gz
  local dados="${XDG_DATA_HOME:-$HOME/.local/share}"
  local config="${XDG_CONFIG_HOME:-$HOME/.config}"
  local bin="$HOME/.local/bin/ferrovia"
  local menu="$dados/applications/cpu-express-ferrovia.desktop"
  local icone="$dados/icons/hicolor/128x128/apps/cpu-express-ferrovia.png"
  local gancho="$config/omarchy/hooks/theme-set.d/cpu-express-ferrovia"
  local marca="cpu-express-ferrovia"
  local iniciar=0 compilar=0 remover=0 arg

  for arg in "$@"; do
    case $arg in
      --iniciar) iniciar=1 ;;
      --compilar) compilar=1 ;;
      --remover) remover=1 ;;
      -h | --help)
        echo "opções: --iniciar (abre com a sessão)  --compilar (usa o código desta pasta)  --remover"
        return 0
        ;;
      *)
        echo "opção desconhecida: $arg (veja --help)" >&2
        return 2
        ;;
    esac
  done

  # Tira só a linha que este instalador escreveu, sem trocar um link por um arquivo.
  tira_inicio() {
    local f novo
    for f in "$config"/hypr/autostart.{lua,conf}; do
      if [[ -f $f ]] && grep -qF "$marca" "$f"; then
        novo=$(grep -vF "$marca" "$f" || true)
        printf '%s\n' "$novo" >"$f"
      fi
    done
  }

  if ((remover)); then
    [[ -x $bin ]] && "$bin" quit >/dev/null 2>&1 || true
    tira_inicio
    rm -f -- "$bin" "$menu" "$icone" "$gancho"
    echo "CPU Express removido. O progresso continua em ${XDG_STATE_HOME:-$HOME/.local/state}/cpu-express-ferrovia"
    return 0
  fi

  if [[ $(uname -s) != Linux ]]; then
    echo "O CPU Express roda no Linux. No navegador: https://pedropasinn.github.io/cpu-express/" >&2
    return 1
  fi

  local aqui='' origem
  if [[ -n ${BASH_SOURCE[0]:-} && -f ${BASH_SOURCE[0]} ]]; then
    aqui=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
  fi
  tmp=$(mktemp -d)
  trap 'rm -rf -- "$tmp"' EXIT

  if ((compilar)); then
    [[ -n $aqui && -f $aqui/Cargo.toml ]] || { echo "--compilar precisa do código: git clone $repo" >&2; return 1; }
    command -v cargo >/dev/null || { echo "Falta o Rust: https://rustup.rs" >&2; return 1; }
    echo "Compilando"
    cargo build --release --locked --manifest-path "$aqui/Cargo.toml" --target-dir "$aqui/target"
    cp "$aqui/target/release/ferrovia" "$aqui/assets/icone.png" "$tmp/"
    origem=$tmp
  elif [[ -n $aqui && -f $aqui/ferrovia && -f $aqui/icone.png ]]; then
    origem=$aqui
  else
    if [[ $(uname -m) != x86_64 ]]; then
      echo "O pacote pronto é para x86_64. Em outras máquinas: git clone $repo && ./cpu-express/ferrovia/install.sh --compilar" >&2
      return 1
    fi
    echo "Baixando a última versão"
    curl -fsSL --proto '=https' -o "$tmp/$pacote" "$repo/releases/latest/download/$pacote"
    curl -fsSL --proto '=https' -o "$tmp/$pacote.sha256" "$repo/releases/latest/download/$pacote.sha256"
    (cd "$tmp" && sha256sum --check --quiet "$pacote.sha256") || { echo "A soma SHA-256 não confere; nada foi instalado." >&2; return 1; }
    tar -xzf "$tmp/$pacote" -C "$tmp" --strip-components=1
    origem=$tmp
  fi

  if ! "$origem/ferrovia" --version >/dev/null 2>&1; then
    echo "O programa não abre neste sistema. Confira se há libxkbcommon e glibc 2.39 ou mais nova:" >&2
    "$origem/ferrovia" --version >&2 || true
    return 1
  fi

  # Quem está jogando volta ao trem na versão nova.
  local aberto=0
  if [[ -x $bin ]] && ! "$bin" status 2>/dev/null | grep -q '"off"'; then
    aberto=1
    "$bin" quit >/dev/null 2>&1 || true
    sleep 0.5
  fi
  install -Dm755 "$origem/ferrovia" "$bin"
  install -Dm644 "$origem/icone.png" "$icone"
  mkdir -p "$(dirname "$menu")"
  cat >"$menu" <<DESKTOP
[Desktop Entry]
Type=Application
Name=CPU Express
Comment=Um trem que acompanha o seu dia na borda da tela
Exec="$bin" toggle
Icon=cpu-express-ferrovia
Categories=Game;Simulation;
DESKTOP
  if [[ -d $config/omarchy ]]; then
    mkdir -p "$(dirname "$gancho")"
    printf '#!/bin/bash\n"%s" reload-theme >/dev/null 2>&1 || true\n' "$bin" >"$gancho"
    chmod 755 "$gancho"
  fi

  if ((iniciar)); then
    tira_inicio
    if [[ -f $config/hypr/autostart.lua ]]; then
      printf 'o.launch_on_start("%s") -- %s\n' "$bin" "$marca" >>"$config/hypr/autostart.lua"
    elif [[ -f $config/hypr/autostart.conf ]]; then
      printf 'exec-once = %s # %s\n' "$bin" "$marca" >>"$config/hypr/autostart.conf"
    else
      echo "Não achei o autostart do Hyprland; para abrir com a sessão, execute: $bin"
    fi
  fi

  if ((aberto)) && [[ -n ${WAYLAND_DISPLAY:-} ]]; then
    setsid -f "$bin" >/dev/null 2>&1 </dev/null
  fi
  echo "Pronto: $("$bin" --version) em $bin"
  echo "Abra pelo menu (CPU Express) ou com: $bin"
}

main "$@"
