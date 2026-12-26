#!/usr/bin/env bash
set -eu
: "${HOME:?HOME must be set}"
cd -- "$(dirname -- "$0")/.."
bin="$HOME/.local/bin"
share="$HOME/.local/share/computer_mummy"
mkdir -p "$bin" "$share" "$HOME/.cache/computer_mummy"
install -m 755 target/release/computer_mummy.exe "$bin/computer_mummy.exe"
install -m 644 scripts/startup.bash "$share/startup.bash"

hook='[[ $- == *i* && -r ~/.local/share/computer_mummy/startup.bash ]] && source ~/.local/share/computer_mummy/startup.bash || true'
if ! grep -Fqx "$hook" "$HOME/.bashrc" 2>/dev/null; then
    printf '\n# Computer Mummy daily report\n%s\n' "$hook" >> "$HOME/.bashrc"
fi
printf 'Installed %s and daily Git Bash report\n' "$bin/computer_mummy.exe"
