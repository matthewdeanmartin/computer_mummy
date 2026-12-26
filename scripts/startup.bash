# Sourced by interactive Git Bash. Keep the common path entirely in Bash.
_computer_mummy_daily_report() {
    local cache="$HOME/.cache/computer_mummy/startup.txt"
    local today stamp report lock
    printf -v stamp '%(%F %H:%M)T' -1
    today=${stamp%% *}
    if [[ -r $cache ]]; then
        report=$(<"$cache")
        if [[ $report == "As of $today "*$'\n'?* ]]; then
            printf '%s\n' "$report"
            return
        fi
    fi

    # Simultaneous new tabs should never wait for another tab's refresh.
    lock="$cache.$today.lock"
    [[ -d ${cache%/*} ]] || mkdir -p "${cache%/*}" || return
    mkdir "$lock" 2>/dev/null || return 0
    # A different tab may have finished while this one was starting mkdir.
    if [[ -r $cache && $(<"$cache") == "As of $today "*$'\n'?* ]]; then
        printf '%s\n' "$(<"$cache")"
    elif report=$("$HOME/.local/bin/computer_mummy.exe" --no-color) && [[ -n $report ]]; then
        printf 'As of %s\n%s\n' "$stamp" "$report"
        printf 'As of %s\n%s\n' "$stamp" "$report" > "$lock/new" && mv -f "$lock/new" "$cache"
    fi
    rmdir "$lock"
}
_computer_mummy_daily_report 2>/dev/null || true
unset -f _computer_mummy_daily_report
