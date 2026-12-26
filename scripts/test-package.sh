#!/usr/bin/env bash
# Exercise the ZIP without touching the user's shell profile or hardware history.
set -euo pipefail
root=$(mktemp -d)
export HOME="$root/test home"
mkdir -p "$HOME"
(cd dist && sha256sum -c -- *.sha256)
mkdir "$root/app"
# Use Windows bsdtar. The tar bundled with Git Bash only supports tar archives.
"$WINDIR/System32/tar.exe" -xf dist/*.zip -C "$root/app"
cd "$root/app"
grep -q 'github.com/matthewdeanmartin/computer_mummy/blob/v.*/docs/index.md' README.md
./computer_mummy.exe --help | grep -F -- '--space DIRECTORY'
bash scripts/install-bashrc.sh
bash scripts/install-bashrc.sh
test "$(grep -c 'source ~/.local/share/computer_mummy' "$HOME/.bashrc")" -eq 1
cmp computer_mummy.exe "$HOME/.local/bin/computer_mummy.exe"
# Stub only the probe. A second invocation must read the cached text.
printf '%s\n' '#!/usr/bin/env bash' 'echo run >> "$HOME/calls"' 'echo sample' > "$HOME/.local/bin/computer_mummy.exe"
for i in 1 2; do
    source "$HOME/.local/share/computer_mummy/startup.bash" > "$HOME/report$i"
done
grep -Fx sample "$HOME/report1"
cmp "$HOME/report1" "$HOME/report2"
test "$(wc -l < "$HOME/calls")" -eq 1
