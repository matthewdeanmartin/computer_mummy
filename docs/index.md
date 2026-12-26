# Computer Mummy for Windows

A terminal report for planning your next PC purchase and investigating disk space. Run it on demand or let Git Bash show it once per session. No account, network access or background service is needed to run the program.

## Get started

Download the Windows x64 ZIP and its SHA-256 file from [Releases](https://github.com/matthewdeanmartin/computer_mummy/releases). From PowerShell in the download folder, compare the following hash to the value in the matching `.sha256` file before extracting the ZIP. Check the file name if you have multiple versions.

```powershell
Get-FileHash .\computer_mummy-*-windows-x86_64.zip -Algorithm SHA256
```

Open the extracted folder in PowerShell and run `.\computer_mummy.exe` for Dashboard. Use `--full` to check the age source and detected computer type. If you know the purchase date, try `.\computer_mummy.exe --since 2019-06-01`. You can also [build from source](development.md).

## Git Bash startup

In Git Bash, run `bash scripts/install-bashrc.sh` from the extracted directory or a release build of the repository. The installer copies the executable to `~/.local/bin` and the script to `~/.local/share/computer_mummy`. It adds a guarded line to `~/.bashrc`. Rerun it to upgrade.

The first interactive shell each local calendar day shows Dashboard. Later shells read a single line from `~/.cache/computer_mummy/dashboard.txt` using Bash built-ins. The time on that line is when the reading was taken. Hardware alerts and low space come first. The summary fits within 120 characters and may wrap in a narrow terminal.

To show Dashboard once a day and keep later tabs silent, put this line **before** the Computer Mummy hook in `~/.bashrc`.

```bash
COMPUTER_MUMMY_SHOW_SUMMARY=0
```

Remove the setting or change it to `1` to restore the one-line summary. Set `NO_COLOR=1` before the hook to suppress color. Both settings take effect in the next shell without a new probe.

No directory scan runs at startup. For live data, run `~/.local/bin/computer_mummy.exe` or use `--one-line` for a short reading. Manual readings leave the daily snapshot unchanged. Delete the snapshot to force a fresh Dashboard next session.

To disable it, remove the Computer Mummy comment and hook from `~/.bashrc`. To uninstall, also remove the installed executable, its startup script and the Computer Mummy cache. See [local state](diagnostics.md#report-behavior) for the separate Windows history.

## Report layouts

Dashboard is the default. Run `./computer_mummy.exe --demo` to compare five layouts for the same fictional laptop. No hardware probe runs and no history is saved. For one example, try `--demo 3` or `--demo timeline`. For live data, use `--layout 3` or `--layout timeline`. Use `--compact` for the original short report.

| Number | Name | What stands out |
| --- | --- | --- |
| 1 | `dashboard` | Replacement month and median time left in a box above free-space bars |
| 2 | `ledger` | Volume sizes, free percentages and changes in a table |
| 3 | `timeline` | Dates when 25%, 50% and 75% of similar machines have been replaced |
| 4 | `watchlist` | Low space, recent changes and a command to investigate |
| 5 | `memento` | A pixel skull alongside the replacement estimate |

The bars show the **free** share of each volume. LOW means under 10% free. A dash in the change column means there is no comparable previous sample or the difference is below 1 GiB. Additional volumes or hardware alerts can extend the report. Color is optional.

## Command reference

| Option | Effect |
| --- | --- |
| `--demo [STYLE]` | Preview one or all summaries using sample data. |
| `--compact` | Show the original short report. |
| `--one-line` | Take a fresh reading and show one line of up to 120 characters. |
| `--version` or `-V` | Print the installed version. |
| `--layout STYLE` | Pick a live summary by name or number. Use separately from `--full`, `--json` and `--space`. |
| `--full` or `--details` | Include parts, component risk, history and Windows counters. |
| `--refresh` | Refresh cached hardware information. Use after a hardware change. |
| `--since YYYY-MM-DD` | Use a known start date for all parts for this run. |
| `--kind laptop` or `--kind desktop` | Override platform detection. |
| `--typical-years N` | Set typical total service life from new, from 1 to 50 years. |
| `--json` | Return structured results for scripts. |
| `--no-color` | Suppress ANSI color. The `NO_COLOR` environment variable also works. |
| `--space DIRECTORY` | Scan logical sizes on demand. May be paired with `--json`. |
| `--help` | Print usage. |

## Understand the report

- [Reading the estimates](estimates.md) explains what changes the dates and probabilities.
- [Disk space and hardware diagnostics](diagnostics.md) covers missing space, SSD warnings and saved data.
- [The math](math.md) works through a laptop example. Download the [PDF](math.pdf) or [LaTeX](math.tex).
