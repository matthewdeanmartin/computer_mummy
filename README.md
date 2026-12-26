# Computer Mummy

A daily *memento mori* for your Windows PC. Open Git Bash to see when you might need a replacement, how much disk space you have left and whether your SSD has anything alarming to say.

```text
As of 2026-12-31 08:15
💀 Computer Mummy     DASHBOARD
╭────────────────────────────────┬───────────────────────────────╮
│  REPLACE AROUND *              │  MEDIAN TIME LEFT             │
│  Dec 2028                      │  2 years                      │
╰────────────────────────────────┴───────────────────────────────╯
  Middle 50%           Oct 2027  →  Sep 2030
  7.8 years old   ·   Built 2019-04-01 (factory record)

  FREE SPACE                              Δ since last run
  C:  █░░░░░░░░░░░░░    40.0/465.0 GiB     -12.0 GiB   LOW
      ↳ page file +4.0 GiB since last run
  E:  ██████░░░░░░░░   204.0/500.0 GiB      +3.0 GiB   OK

  HARDWARE
  NVMe C: E:   5% endurance used   0 media errors   no critical warnings
  RAM   12.0 of 32.0 GiB in use
──────────────────────────────────────────────────────────────────
  * Rough planning estimate. Hardware may fail sooner or last longer.
```

[Product page](https://matthewdeanmartin.github.io/computer_mummy/) · [User guide](docs/index.md) · [Contributing](CONTRIBUTING.md)

## Installation

**Windows x64.** Extract the Windows ZIP from [GitHub Releases](https://github.com/matthewdeanmartin/computer_mummy/releases). Run `.\computer_mummy.exe` in PowerShell, or run this from the extracted folder in [Git Bash](https://gitforwindows.org/) for the daily report.

```bash
bash scripts/install-bashrc.sh
```

To upgrade, rerun the installer from the new ZIP. Check the version with `computer_mummy.exe --version`. You can also [build from source](docs/development.md).

## Usage

Dashboard is the default. Use `--compact` for the original short report. Try `computer_mummy.exe --demo` to compare five colored reports with sample data. Use `--demo 3` to preview the timeline alone or `--layout 3` to see it with live readings. [Layout guide](docs/index.md#report-layouts)

The first Git Bash session each day shows Dashboard. Later sessions show one cached line of up to 120 characters. For just the daily Dashboard, set `COMPUTER_MUMMY_SHOW_SUMMARY=0` **above the Computer Mummy hook** in `~/.bashrc`. [Startup settings](docs/index.md#git-bash-startup)

Run `~/.local/bin/computer_mummy.exe` for a fresh Dashboard or add `--one-line` for a fresh summary.

## Advanced usage

From PowerShell in the extracted directory, try the following commands.

```powershell
.\computer_mummy.exe --full --since 2019-06-01
.\computer_mummy.exe --kind laptop --typical-years 7
.\computer_mummy.exe --refresh --json
.\computer_mummy.exe --space C:\
```

The last command scans for large files and directories. It can take minutes and never runs at startup. [All options](docs/index.md#command-reference) · [Investigating missing space](docs/diagnostics.md)

## Short version of how it works

Computer Mummy estimates how much longer similar machines stay in use, given that yours still works today. A separate calculation estimates the chance of needing a repair. Disk and supported NVMe readings come from Windows. Reports stay on your machine.

[Evidence and assumptions](docs/estimates.md) · [Math](docs/math.md) · [PDF](docs/math.pdf)

## Prior art

- [CrystalDiskInfo](https://crystalmark.info/en/software/crystaldiskinfo/) shows drive health and SMART counters.
- [WinDirStat](https://windirstat.net/) visualizes which files and folders take up space.
- [Fastfetch](https://github.com/fastfetch-cli/fastfetch) displays system information in your terminal.
