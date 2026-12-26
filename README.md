# Computer Mummy

A Rust CLI for checking free space at shell startup and investigating sudden drops on Windows. A nearly full volume tells you about capacity. Hardware service life remains unknown.

```powershell
cargo build --release
.\target\release\computer_mummy.exe
.\target\release\computer_mummy.exe --refresh --full --no-color
.\target\release\computer_mummy.exe --space "$env:LOCALAPPDATA"
.\target\release\computer_mummy.exe --space C:\ --json
```

## When space disappears

1. Run `computer_mummy --full` during the drop and again after it clears. Compare free space, RAM use and the allocated length of each visible `pagefile.sys`. A growing page file can coincide with falling free space. The samples cannot identify the responsible process.
2. Use `--space C:\` to rank the 12 largest immediate entries and 12 largest individual files. Repeat on a large directory to drill down. A third list groups the current sizes of files created in the last seven days where creation dates are available. This misses growth of existing files and doesn't subtract deletions. Scans are read-only, run only on request and may take minutes. They don't save a file inventory or record a hardware sample.
3. Treat scan sizes as logical lengths. The lists overlap. Hard links can be counted repeatedly, sparse files and compression affect allocation, and the scan skips links and Windows reparse points. Check the read error count for incomplete coverage. Use the volume reading for actual free space.

## What can the hardware tell us?

On supported Windows NVMe drives, each live report reads the [NVMe SMART health log](https://learn.microsoft.com/en-us/windows/win32/api/nvme/ns-nvme-nvme_health_info_log) with a metadata-only handle. The report groups drive letters by disk number. The endurance percentage is the controller's estimate of how much of its write endurance has been consumed. It can exceed 100% and cannot predict a failure date. Media errors are cumulative and critical warnings describe the current state. The full report adds spare capacity, temperature when reported, power-on hours and host writes in decimal TB.

The detailed Windows probe lists RAM modules and counts WHEA hardware events over the last 30 days or the retained System log, whichever is shorter. These events can involve many different components. Zero events means none were logged in that interval. The report omits the count if the query fails.

CPU launch dates and RAM datasheets can date a design. They cannot establish when an individual part went into service. [Microsoft's consumer PC study](https://www.microsoft.com/en-us/research/publication/cycles-cells-and-platters-an-empirical-analysis-of-hardware-failures-on-a-million-consumer-pcs/) found recurring hardware faults, but gives no model-specific retirement date.

## Report behavior

- Each report reads live free space and memory. The compact view flags volumes below 10% free and shows changes of at least 1 GiB since the previous report for the same mount and capacity.
- `--full` (also `--details`) adds hardware details, visible Windows paging and hibernation files, and the last six observations with local times. The page file figure is file size, not current usage.
- `--refresh` rebuilds the hardware cache, including a PowerShell probe for Windows wear counters, memory modules and hardware events. A full report also runs this probe on cache miss. Ordinary startup skips PowerShell. [Windows wear counters](https://learn.microsoft.com/en-us/windows-hardware/drivers/storage/msft-storagereliabilitycounter#properties) provide a fallback when native SMART readings are missing. Access and device support vary.
- `--json` emits hardware, current and previous samples with byte counts and Unix timestamps. The old component estimates and countdown fields have been removed. Hardware lifespan is null. With `--space`, JSON contains the directory scan instead.
- `--no-color` or the `NO_COLOR` environment variable disables ANSI output.
- On Windows, `%LOCALAPPDATA%\computer_mummy\state.json` holds hardware data for 12 hours and up to 96 report samples. The old `report.json` is ignored. No background monitoring runs between invocations.

## Optional Git Bash startup

From Git Bash, run `make install-bashrc` or `cargo build --release && bash scripts/install-bashrc.sh`. This installs the release executable in `~/.local/bin`, copies the startup script to `~/.local/share/computer_mummy` and adds one interactive hook to `~/.bashrc`. Run the installer again after upgrading.

The first interactive shell each local calendar day runs the compact report. Later shells display the timestamped snapshot in `~/.cache/computer_mummy/startup.txt` using Bash built-ins. Startup never scans directories. For a live reading anytime, run `~/.local/bin/computer_mummy.exe`. Manual runs leave the daily snapshot unchanged.

To disable startup, remove the Computer Mummy hook from `~/.bashrc`. To run development checks, use `make check` or `cargo fmt --check`, `cargo test` and `cargo check`.
