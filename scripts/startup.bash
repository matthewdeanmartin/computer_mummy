# Cache one colored reading. A plain shell can reuse it without another probe.
_computer_mummy_display() {
    local text=$1
    if [[ -v NO_COLOR ]]; then
        local ansi=$'\e''\[[0-9;]+m'
        while [[ $text =~ $ansi ]]; do
            text=${text//"${BASH_REMATCH[0]}"/}
        done
    fi
    printf '%s\n' "$text"
}

# The cache starts with DATE<TAB>SUMMARY, followed by the full Dashboard.
# A valid hit counts even when the user has disabled the one-line display.
_computer_mummy_cached_summary() {
    local day summary
    [[ -r $1 ]] && IFS=$'\t' read -r day summary < "$1" || return 1
    [[ $day == "$2" && -n $summary ]] || return 1
    if [[ ${COMPUTER_MUMMY_SHOW_SUMMARY:-1} != 0 ]]; then
        _computer_mummy_display "$summary"
    fi
    return 0
}

# Sourced by interactive Git Bash. Keep the common path entirely in Bash.
_computer_mummy_daily_report() {
    local cache="$HOME/.cache/computer_mummy/dashboard.txt"
    local today stamp report lock summary
    printf -v stamp '%(%F %H:%M)T' -1
    today=${stamp%% *}
    _computer_mummy_cached_summary "$cache" "$today" && return 0

    # Simultaneous new tabs should never wait for another tab's refresh.
    lock="$cache.$today.lock"
    [[ -d ${cache%/*} ]] || mkdir -p "${cache%/*}" || return
    mkdir "$lock" 2>/dev/null || return 0
    # A different tab may have finished while this one was starting mkdir.
    if ! _computer_mummy_cached_summary "$cache" "$today" &&
        report=$(env -u NO_COLOR "$HOME/.local/bin/computer_mummy.exe" --startup) &&
        [[ $report == ?*$'\n'?* ]]; then
        summary=${report%%$'\n'*}
        report="As of $stamp"$'\n'"${report#*$'\n'}"
        _computer_mummy_display "$report"
        printf '%s\t%s\n%s\n' "$today" "$summary" "$report" > "$lock/new" && mv -f "$lock/new" "$cache"
    fi
    rmdir "$lock"
}
_computer_mummy_daily_report 2>/dev/null || true
unset -f _computer_mummy_daily_report _computer_mummy_display _computer_mummy_cached_summary
