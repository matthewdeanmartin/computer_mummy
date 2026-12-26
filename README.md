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

## Report behavior

- Each report reads live free space and memory. The compact view flags volumes below 10% free and shows changes of at least 1 GiB since the previous report for the same mount and capacity.
- `--full` (also `--details`) adds hardware details, visible Windows paging and hibernation files, and the last six observations with local times. The page file figure is file size, not current usage.
- `--refresh` rebuilds the hardware cache and asks Windows for physical device wear. A full report also probes wear on cache miss. Ordinary startup skips the PowerShell probe on a cache miss. [Windows reports the wear indicator as a percentage](https://learn.microsoft.com/en-us/windows-hardware/drivers/storage/msft-storagereliabilitycounter#properties). Access and device support vary. The BIOS release date and Windows install date don't establish component ages.
- `--json` emits hardware, current and previous samples with byte counts and Unix timestamps. The old component estimates and countdown fields have been removed. Hardware lifespan is null. With `--space`, JSON contains the directory scan instead.
- `--no-color` or the `NO_COLOR` environment variable disables ANSI output.
- On Windows, `%LOCALAPPDATA%\computer_mummy\state.json` holds hardware data for 12 hours and up to 96 report samples. The old `report.json` is ignored. No background monitoring runs between invocations.

## Optional Git Bash startup

From Git Bash, run `make install-bashrc` or `cargo build --release && bash scripts/install-bashrc.sh`. This installs the release executable in `~/.local/bin`, copies the startup script to `~/.local/share/computer_mummy` and adds one interactive hook to `~/.bashrc`. Run the installer again after upgrading.

The first interactive shell each local calendar day runs the compact report. Later shells display the timestamped snapshot in `~/.cache/computer_mummy/startup.txt` using Bash built-ins. Startup never scans directories. For a live reading anytime, run `~/.local/bin/computer_mummy.exe`. Manual runs leave the daily snapshot unchanged.

To disable startup, remove the Computer Mummy hook from `~/.bashrc`. To run development checks, use `make check` or `cargo fmt --check`, `cargo test` and `cargo check`.
