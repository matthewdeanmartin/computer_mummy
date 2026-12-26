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
version=$(./computer_mummy.exe --version)
test -f "$OLDPWD/dist/computer_mummy-${version##* }-windows-x86_64.zip"
bash scripts/install-bashrc.sh
bash scripts/install-bashrc.sh
test "$(grep -c 'source ~/.local/share/computer_mummy' "$HOME/.bashrc")" -eq 1
cmp computer_mummy.exe "$HOME/.local/bin/computer_mummy.exe"
# Stub only the probe. A second invocation must read the cached text.
cat > "$HOME/.local/bin/computer_mummy.exe" <<'PROBE'
#!/usr/bin/env bash
echo run >> "$HOME/calls"
[[ $# == 0 && ! -v NO_COLOR ]] || exit 1
printf '\033[1;36mDASHBOARD\033[0m\n'
PROBE
for i in 1 2; do
    NO_COLOR=1 source "$HOME/.local/share/computer_mummy/startup.bash" > "$HOME/report$i"
done
grep -Fx DASHBOARD "$HOME/report1"
cmp "$HOME/report1" "$HOME/report2"
unset NO_COLOR
source "$HOME/.local/share/computer_mummy/startup.bash" > "$HOME/color"
grep -Fx $'\033[1;36mDASHBOARD\033[0m' "$HOME/color"
test "$(wc -l < "$HOME/calls")" -eq 1
