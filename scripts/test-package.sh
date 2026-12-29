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
[[ $# == 1 && $1 == --startup && ! -v NO_COLOR ]] || exit 1
printf '\033[1;36mSUMMARY\033[0m\n'
printf '\033[1;36mDASHBOARD\033[0m\n'
PROBE
unset COMPUTER_MUMMY_SHOW_SUMMARY
hook="$HOME/.local/share/computer_mummy/startup.bash"
for i in 1 2; do
    # shellcheck source=/dev/null
    NO_COLOR=1 source "$hook" > "$HOME/report$i"
done
grep -Fx DASHBOARD "$HOME/report1"
test "$(wc -l < "$HOME/report1")" -eq 2
test "$(cat "$HOME/report2")" == SUMMARY
test "$(wc -l < "$HOME/report2")" -eq 1
unset NO_COLOR
# shellcheck source=/dev/null
source "$hook" > "$HOME/color"
grep -Fx $'\033[1;36mSUMMARY\033[0m' "$HOME/color"
export COMPUTER_MUMMY_SHOW_SUMMARY=0
# shellcheck source=/dev/null
source "$hook" > "$HOME/quiet"
test ! -s "$HOME/quiet"
test "$(wc -l < "$HOME/calls")" -eq 1

# An older cache must still trigger a fresh Dashboard even in quiet mode.
printf '2000-01-01\tSTALE\n' > "$HOME/.cache/computer_mummy/dashboard.txt"
# shellcheck source=/dev/null
source "$hook" > "$HOME/new-day"
grep -Fx $'\033[1;36mDASHBOARD\033[0m' "$HOME/new-day"
# shellcheck source=/dev/null
source "$hook" > "$HOME/quiet"
test ! -s "$HOME/quiet"
test "$(wc -l < "$HOME/calls")" -eq 2
