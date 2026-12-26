# Computer Mummy

A daily *memento mori* for your Windows PC. Open Git Bash to see when you might need a replacement, how much disk space you have left and whether your SSD has anything alarming to say.

```text
As of 2026-12-26 08:15
💀 Computer Mummy
Plan for replacement around Dec 2028* · Median time left: 2 years
Middle 50% of replacement dates: Oct 2027 to Sep 2030
Built 2019-03-29 (Lenovo factory record) · Age used for forecast: 7.7 years
C: 52.0 GiB free of 462.9 GiB · +1.8 GiB free since last run
E: 195.1 GiB free of 486.8 GiB
NVMe SMART (C: E:) · 5% endurance used · 0 media errors · no critical warnings
* Replacement timing is a planning estimate. Hardware may last longer or fail sooner.
```

[Product page](https://matthewdeanmartin.github.io/computer_mummy/) · [User guide](docs/index.md) · [Contributing](CONTRIBUTING.md)

## Installation

**Windows x64.** Extract the Windows ZIP from [GitHub Releases](https://github.com/matthewdeanmartin/computer_mummy/releases). Run `.\computer_mummy.exe` in PowerShell, or run this from the extracted folder in [Git Bash](https://gitforwindows.org/) for the daily report.

```bash
bash scripts/install-bashrc.sh
```

If no ZIP is published yet, [build from source](docs/development.md). No administrator access is needed.

## Usage

Try `computer_mummy.exe --demo` to compare five colored reports with sample data. Use `--demo 3` to preview the timeline alone or `--layout 3` to see it with live readings. [Layout guide](docs/index.md#report-layouts)

Open Git Bash. The first session each day takes a reading. Later sessions display the same timestamped report immediately. Nothing runs in the background. For a fresh reading, run `~/.local/bin/computer_mummy.exe`. [Managing the startup hook](docs/index.md#git-bash-startup)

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
