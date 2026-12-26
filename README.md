# Computer Mummy

A Rust CLI for checking free space, investigating sudden drops on Windows and estimating the risk of a hardware failure. The forecast runs offline.

```powershell
cargo build --release
.\target\release\computer_mummy.exe
.\target\release\computer_mummy.exe --refresh --full --no-color
.\target\release\computer_mummy.exe --full --since 2019-06-01
.\target\release\computer_mummy.exe --space "$env:LOCALAPPDATA"
.\target\release\computer_mummy.exe --space C:\ --json
```

## Reading the forecast

The daily report estimates the chance that at least one covered part will fail within one, three and five years from the snapshot. The median is when the model reaches a 50% chance of the first failure. A repairable failure counts. This excludes the display, battery, cooling system, accidents and software. Use `--full` to see each part, the age estimate, its baseline and the survival adjustment.

The [offline model](src/forecast.rs) uses these population figures as rough first-year probabilities. Puget reports field failures among components sold, with varying follow-up. Treating those percentages as one-year probabilities is an assumption. Backblaze reports failures per drive-year, which we approximate as a one-year probability.

| Part | Baseline | Evidence |
| --- | ---: | --- |
| Motherboard | 1.00% | [Puget Systems 2024, motherboards in the field](https://www.pugetsystems.com/labs/articles/puget-systems-most-reliable-hardware-of-2024/) |
| CPU | 0.34% | [Puget Systems 2016, Intel Core i3/i5/i7 field failures](https://www.pugetsystems.com/labs/articles/most-reliable-pc-hardware-of-2016-872/) |
| RAM, per module | 0.16% | [Puget Systems 2024, memory in the field](https://www.pugetsystems.com/labs/articles/puget-systems-most-reliable-hardware-of-2024/) |
| SSD, per physical NVMe disk with SMART data | 0.89% | [Backblaze 2022, lifetime annualized failure rate of server boot SSDs](https://www.backblaze.com/blog/ssd-edition-2022-drive-stats-review/) |

The same class averages apply across models. We assume one RAM module if inventory is missing. Ordinary startup reuses the last detailed inventory, so run `--refresh` after a hardware change. SMART warnings, rising media errors and WHEA events appear as separate alerts. These sources give no reliable conversion from a logged event to an individual component's failure probability. Free space and RAM usage carry no failure penalty.

### Estimating age

Use `--since YYYY-MM-DD` for a one-run estimate with a known start date for all parts. Otherwise the model uses the midpoint of CPU launch and BIOS release when those dates are available in order. The offline launch lookup currently covers the [Intel i7-8750H](https://www.intel.com/content/www/us/en/products/sku/134906/intel-core-i78750h-processor-9m-cache-up-to-4-10-ghz/specifications.html) and [i5-8300H](https://www.intel.com/content/www/us/en/products/sku/134876/intel-core-i58300h-processor-8m-cache-up-to-4-00-ghz/specifications.html), both Q2 2018. Other CPUs use the BIOS date. With no usable date, the model starts at age zero.

By default parts share the platform age. For the M471A4G43MB1-CTD we cap that age at the time since [Samsung's May 2018 product guide](https://download.semiconductor.samsung.com/resources/product-guide/DDR4_Product_guide_May.18.pdf#page=10). SSD power-on time supplies a lower bound for that drive. Replacements and firmware updates can skew the estimates.

### How survival changes the odds

Each part has cumulative hazard `H(t) = p/(1-p) × t^b` before adjusting for machine-specific risk. The age exponent `b` comes from the change in malfunction odds between one year (4.7%) and three years (20.4%) in [SquareTrade's 2009 laptop study, figure 1](https://www.squaretrade.co.uk/htm/pdf/SquareTrade_laptop_reliability_1109.pdf#page=3). We use the ratio of those odds to fit the curve. Applying that shape to individual parts and extending it beyond three years are assumptions. The long-range median is especially uncertain.

The model gives the machine a shared, unobserved risk multiplier with a Gamma prior of shape 1 and rate 1. Assuming the installed parts have survived their estimated ages, the posterior rate becomes `R = 1 + sum(H(age))` and the mean multiplier becomes `1/R`. For a future interval, sum the increases in cumulative hazard for the parts of interest to get `D`. The conditional failure probability is `D/(R+D)`. This gives survivors credit while still allowing wear to increase with age. The calculation starts from the same prior every time so opening more shells adds no survival evidence.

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
- `--json` emits hardware, current and previous samples with byte counts and Unix timestamps. The `forecast` object replaces the old null `hardware_lifespan_months` field. Its probability arrays use fractions in the order specified by `horizons_years`. Each component includes its source URL. With `--space`, JSON contains the directory scan instead.
- `--no-color` or the `NO_COLOR` environment variable disables ANSI output.
- On Windows, `%LOCALAPPDATA%\computer_mummy\state.json` holds hardware data for 12 hours and up to 96 report samples. The old `report.json` is ignored. No background monitoring runs between invocations.

## Optional Git Bash startup

From Git Bash, run `make install-bashrc` or `cargo build --release && bash scripts/install-bashrc.sh`. This installs the release executable in `~/.local/bin`, copies the startup script to `~/.local/share/computer_mummy` and adds one interactive hook to `~/.bashrc`. Run the installer again after upgrading.

The first interactive shell each local calendar day runs the compact report. Later shells display the timestamped snapshot in `~/.cache/computer_mummy/startup.txt` using Bash built-ins. Startup never scans directories. For a live reading anytime, run `~/.local/bin/computer_mummy.exe`. Manual runs leave the daily snapshot unchanged.

To disable startup, remove the Computer Mummy hook from `~/.bashrc`. To run development checks, use `make check` or `cargo fmt --check`, `cargo test` and `cargo check`.
