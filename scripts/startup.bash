# Cache one colored reading. A plain shell can reuse it without another probe.
_computer_mummy_display_dashboard() {
    local text=$1
    if [[ -v NO_COLOR ]]; then
        local ansi=$'\e''\[[0-9;]+m'
        while [[ $text =~ $ansi ]]; do
            text=${text//"${BASH_REMATCH[0]}"/}
        done
    fi
    printf '%s\n' "$text"
}

# Sourced by interactive Git Bash. Keep the common path entirely in Bash.
_computer_mummy_daily_report() {
    local cache="$HOME/.cache/computer_mummy/dashboard.txt"
    local today stamp report lock
    printf -v stamp '%(%F %H:%M)T' -1
    today=${stamp%% *}
    if [[ -r $cache ]]; then
        report=$(<"$cache")
        if [[ $report == "As of $today "*$'\n'?* ]]; then
            _computer_mummy_display_dashboard "$report"
            return
        fi
    fi

    # Simultaneous new tabs should never wait for another tab's refresh.
    lock="$cache.$today.lock"
    [[ -d ${cache%/*} ]] || mkdir -p "${cache%/*}" || return
    mkdir "$lock" 2>/dev/null || return 0
    # A different tab may have finished while this one was starting mkdir.
    if [[ -r $cache && $(<"$cache") == "As of $today "*$'\n'?* ]]; then
        _computer_mummy_display_dashboard "$(<"$cache")"
    elif report=$(env -u NO_COLOR "$HOME/.local/bin/computer_mummy.exe") && [[ -n $report ]]; then
        report="As of $stamp"$'\n'"$report"
        _computer_mummy_display_dashboard "$report"
        printf '%s\n' "$report" > "$lock/new" && mv -f "$lock/new" "$cache"
    fi
    rmdir "$lock"
}
_computer_mummy_daily_report 2>/dev/null || true
unset -f _computer_mummy_daily_report _computer_mummy_display_dashboard
