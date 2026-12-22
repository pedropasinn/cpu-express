#!/usr/bin/env bash
# Instala o CPU Express no Omarchy (3 ou 4), só para o seu usuário e sem sudo.
#   ./install.sh                 compila e integra
#   ./install.sh --sem-barra     não mexe na barra
#   ./install.sh --sem-atalhos   não cria SUPER+R
#   ./install.sh --sem-autostart não abre junto com a sessão
#   ./install.sh --remover       desfaz tudo; o progresso salvo fica
set -euo pipefail

here=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
bin="$HOME/.local/bin/cpu-express"
apps="$HOME/.local/share/applications/cpu-express.desktop"
icon="$HOME/.local/share/icons/hicolor/128x128/apps/cpu-express.png"
hook="$HOME/.config/omarchy/hooks/theme-set.d/cpu-express"
hypr="$HOME/.config/hypr"
shell_json="$HOME/.config/omarchy/shell.json"
begin=">>> cpu-express >>>"
end="<<< cpu-express <<<"

bar=1 binds=1 autostart=1 remove=0
for arg in "$@"; do
  case $arg in
    --sem-barra) bar=0 ;;
    --sem-atalhos) binds=0 ;;
    --sem-autostart) autostart=0 ;;
    --remover) remove=1 ;;
    -h | --help) sed -n '2,7p' "${BASH_SOURCE[0]}" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) echo "opção desconhecida: $arg (veja --help)" >&2; exit 2 ;;
  esac
done

say() { printf '  %s\n' "$*"; }

# Uma cópia do arquivo como estava antes da primeira instalação.
backup() {
  if [[ -f $1 && ! -e $1.antes-do-cpu-express ]] && ! grep -q cpu-express "$1"; then
    cp -- "$1" "$1.antes-do-cpu-express"
  fi
}

# Escreve pelo caminho real, para não trocar um link de dotfiles por um arquivo.
drop_block() {
  [[ -f $1 ]] && grep -qF "$begin" "$1" || return 0
  local tmp
  tmp=$(mktemp)
  awk -v b="$begin" -v e="$end" 'index($0,b){skip=1} !skip{print} index($0,e){skip=0}' "$1" >"$tmp"
  cat "$tmp" >"$1"
  rm -f "$tmp"
}

# add_block arquivo comentário texto
add_block() {
  mkdir -p "$(dirname "$1")"
  backup "$1"
  drop_block "$1"
  if [[ -s $1 && -n $(tail -c1 "$1") ]]; then echo >>"$1"; fi
  printf '%s %s\n%s\n%s %s\n' "$2" "$begin" "$3" "$2" "$end" >>"$1"
}

edit_json() {
  local tmp
  tmp=$(mktemp)
  if jq "$@" "$shell_json" >"$tmp" && [[ -s $tmp ]]; then
    cat "$tmp" >"$shell_json"
    rm -f "$tmp"
    omarchy-shell shell reloadConfig >/dev/null 2>&1 || true
  else
    rm -f "$tmp"
    return 1
  fi
}

bar_remove='if (.bar.layout | type) == "object" then
  .bar.layout |= map_values(if type == "array" then map(select((type != "object") or .id != "cpu-express")) else . end)
else . end'

if ((remove)); then
  echo "Removendo o CPU Express"
  [[ -x $bin ]] && "$bin" quit >/dev/null 2>&1 || true
  for f in "$hypr"/{bindings,autostart}.{lua,conf}; do drop_block "$f"; done
  if [[ -f $shell_json ]] && command -v jq >/dev/null && grep -q '"cpu-express"' "$shell_json"; then
    edit_json "$bar_remove" || say "não consegui editar $shell_json; tire o módulo cpu-express à mão"
  fi
  rm -f -- "$bin" "$apps" "$icon" "$hook"
  say "pronto. Seu progresso continua em ~/.local/state/cpu-express"
  exit 0
fi

echo "Instalando o CPU Express"
if ! command -v cargo >/dev/null; then
  echo "Falta o Rust. No Omarchy: omarchy-install-dev-env rust   (ou: sudo pacman -S rust)" >&2
  exit 1
fi
say "compilando"
target="${CARGO_TARGET_DIR:-$here/target}"
cargo build --release --locked --quiet --manifest-path "$here/Cargo.toml" --target-dir "$target"

was_running=0
if [[ -x $bin ]] && ! "$bin" status 2>/dev/null | grep -q '"off"'; then
  was_running=1
  "$bin" quit || true
  sleep 0.3
fi
install -Dm755 "$target/release/cpu-express" "$bin"
install -Dm644 "$here/assets/icone.png" "$icon"
mkdir -p "$(dirname "$apps")"
cat >"$apps" <<DESKTOP
[Desktop Entry]
Type=Application
Name=CPU Express
Comment=Um roguelite ferroviário na borda da tela
Exec=$bin toggle
Icon=cpu-express
Categories=Game;
DESKTOP
say "programa em $bin"

if [[ -f $hypr/bindings.lua ]]; then
  flavor=lua
elif [[ -f $hypr/bindings.conf ]]; then
  flavor=conf
else
  flavor=
  say "não achei a configuração do Omarchy em $hypr; crie os atalhos por conta própria"
fi

# Um atalho seu nunca é tomado.
taken() { # tecla-extra ("" ou SHIFT)
  local file="$hypr/bindings.$flavor" mask=64 pattern
  [[ $1 == SHIFT ]] && mask=65
  if [[ $flavor == lua ]]; then
    pattern="^[^-]*\"SUPER ?\+ ?${1:+$1 ?\+ ?}R\""
  else
    pattern="^ *bind[a-z]* *= *SUPER ?${1:+$1 ?}, *R *,"
  fi
  if awk -v b="$begin" -v e="$end" 'index($0,b){s=1} !s{print} index($0,e){s=0}' "$file" | grep -qiE "$pattern"; then
    return 0
  fi
  [[ -n ${HYPRLAND_INSTANCE_SIGNATURE:-} ]] && command -v jq >/dev/null &&
    hyprctl binds -j 2>/dev/null | jq -e --argjson m "$mask" \
      'any(.[]; .modmask == $m and (.key | ascii_upcase) == "R" and ((.description // "") | startswith("CPU Express") | not))' >/dev/null 2>&1
}

if ((binds)) && [[ -n $flavor ]]; then
  text=
  add() { # modificador descrição comando
    local combo="SUPER${1:+ + $1} + R"
    if taken "$1"; then
      say "$combo já é seu; escolha outra tecla para: $bin $3"
      return
    fi
    if [[ $flavor == lua ]]; then
      text+="${text:+$'\n'}o.bind(\"$combo\", \"$2\", \"$bin $3\")"
    else
      text+="${text:+$'\n'}bindd = SUPER${1:+ $1}, R, $2, exec, $bin $3"
    fi
    say "$combo: $2"
  }
  add "" "CPU Express: painel" toggle
  add SHIFT "CPU Express: faixa" strip
  comment="#"
  [[ $flavor == lua ]] && comment="--"
  if [[ -n $text ]]; then
    add_block "$hypr/bindings.$flavor" "$comment" "$text"
  else
    drop_block "$hypr/bindings.$flavor"
  fi
fi

if ((autostart)); then
  case $flavor in
    lua) add_block "$hypr/autostart.lua" "--" "o.launch_on_start(\"$bin\")" ;;
    conf) add_block "$hypr/autostart.conf" "#" "exec-once = uwsm app -- $bin" ;;
  esac
  [[ -n $flavor ]] && say "abre junto com a sessão"
fi

if [[ -d $HOME/.config/omarchy || -d $HOME/.local/state/omarchy ]]; then
  mkdir -p "$(dirname "$hook")"
  printf '#!/bin/bash\n"%s" reload-theme >/dev/null 2>&1 || true\n' "$bin" >"$hook"
  chmod 755 "$hook"
  say "acompanha a troca de tema"
fi

if ((bar)); then
  defaults="${OMARCHY_PATH:-/usr/share/omarchy}/config/omarchy/shell.json"
  if [[ $flavor == lua ]] && command -v jq >/dev/null && [[ -s $shell_json || -s $defaults ]]; then
    if [[ ! -s $shell_json ]]; then
      # A barra não combina arquivos: a personalização parte da cópia completa.
      mkdir -p "$(dirname "$shell_json")"
      cp -- "$defaults" "$shell_json"
    else
      backup "$shell_json"
    fi
    if edit_json --arg b "$bin" "$bar_remove"' | if (.bar.layout.right | type) == "array" then
        .bar.layout.right |= [{id: "cpu-express", type: "command", exec: ($b + " status"), interval: 3,
          onClick: ($b + " toggle"), onRightClick: ($b + " pause")}] + . else error("sem barra") end' 2>/dev/null; then
      say "ícone na barra (clique abre, botão direito pausa)"
    else
      say "não reconheci a barra em $shell_json; ela ficou como estava"
    fi
  elif [[ -f $HOME/.config/waybar/config.jsonc ]]; then
    say "para o ícone na Waybar, siga a seção \"Waybar\" do README"
  fi
fi

if [[ -n ${WAYLAND_DISPLAY:-} ]] && { ((autostart)) || ((was_running)); }; then
  setsid -f "$bin" >/dev/null 2>&1 </dev/null
  say "a faixa já está na sua tela"
fi
echo "Boa viagem."
