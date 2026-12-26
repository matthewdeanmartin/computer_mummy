#!/usr/bin/env bash
set -eu
: "${HOME:?HOME must be set}"
cd -- "$(dirname -- "$0")/.."
bin="$HOME/.local/bin"
share="$HOME/.local/share/computer_mummy"
mkdir -p "$bin" "$share" "$HOME/.cache/computer_mummy"
exe=target/release/computer_mummy.exe
if [[ -f computer_mummy.exe ]]; then
    exe=computer_mummy.exe
fi
install -m 755 "$exe" "$bin/computer_mummy.exe"
install -m 644 scripts/startup.bash "$share/startup.bash"

hook='[[ $- == *i* && -r ~/.local/share/computer_mummy/startup.bash ]] && source ~/.local/share/computer_mummy/startup.bash || true'
if ! grep -Fqx "$hook" "$HOME/.bashrc" 2>/dev/null; then
    printf '\n# Computer Mummy daily report\n%s\n' "$hook" >> "$HOME/.bashrc"
fi
printf 'Installed %s and daily Git Bash report\n' "$bin/computer_mummy.exe"
