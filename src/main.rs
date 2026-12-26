mod dates;
mod forecast;
mod layouts;
#[cfg(windows)]
mod nvme;
mod replacement;
mod space;
mod summary;
mod vintage;

use chrono::{DateTime, Local, Utc};
use serde::{Deserialize, Serialize};
use std::{env, fs, io, path::PathBuf, process::ExitCode};
use sysinfo::{CpuRefreshKind, DiskRefreshKind, Disks, System};

const GIB: u64 = 1 << 30;
const CACHE_SECONDS: i64 = 12 * 3600;
const HISTORY_LIMIT: usize = 96;
const WEAR_SOURCE: &str = "Windows MSFT_StorageReliabilityCounter.Wear";
const HELP: &str = "Computer Mummy
  computer_mummy [--full | --details] [--refresh] [--no-color] [--json] [--since YYYY-MM-DD]
                 [--kind laptop|desktop] [--typical-years N] [--layout STYLE | --compact | --one-line]
  computer_mummy --demo [STYLE] [--no-color]
  computer_mummy --space DIRECTORY [--json]

The headline estimates time to replacement. --full also shows component failure risks.
Free space, RAM and supported NVMe SMART readings are live.
--refresh probes hardware including Windows wear counters (cached for 12 hours).
--since sets the machine's in-service date for this forecast only.
--kind overrides Windows platform detection for this run.
--typical-years sets the median total time you keep a new machine, in years.
--space ranks directory entries and large files by logical size. It can take minutes.
--demo previews all five layouts or one STYLE using sample data only.
--layout selects a live summary. Use 1 dashboard, 2 ledger, 3 timeline,
         4 watchlist or 5 memento. Dashboard is the default.
--compact shows the original short report.
--one-line shows a fresh reading in at most 120 characters.
--version prints the installed version.";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("computer_mummy: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> io::Result<()> {
    let (mut refresh, mut full, mut json) = (false, false, false);
    let mut color = env::var_os("NO_COLOR").is_none();
    let mut root = None;
    let mut since = None;
    let mut kind = None;
    let mut typical = None;
    let today = Local::now().date_naive();
    let mut demo = false;
    let mut compact = false;
    let mut one_line = false;
    let mut startup = false;
    let mut layout = None;
    let mut args = env::args().skip(1).peekable();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--version" | "-V" => {
                println!("Computer Mummy {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--compact" => compact = true,
            "--one-line" => one_line = true,
            // The Git Bash hook requests both formats in a single process.
            "--startup" => startup = true,
            "--demo" if !demo => {
                demo = true;
                if layout.is_none()
                    && let Some(value) = args.next_if(|s| !s.starts_with('-'))
                {
                    layout = Some(layouts::Layout::parse(&value)?);
                }
            }
            "--layout" if layout.is_none() => {
                layout = Some(layouts::Layout::parse(&args.next().unwrap_or_default())?);
            }
            "--refresh" => refresh = true,
            "--json" => json = true,
            "--full" | "--details" => full = true,
            "--no-color" => color = false,
            "--since" if since.is_none() => {
                since = Some(forecast::service_date(
                    &args.next().unwrap_or_default(),
                    today,
                )?);
            }
            "--kind" if kind.is_none() => {
                kind = Some(replacement::Kind::parse(&args.next().unwrap_or_default())?);
            }
            "--typical-years" if typical.is_none() => {
                typical = Some(replacement::typical(&args.next().unwrap_or_default())?);
            }
            "--space" if root.is_none() => {
                let path = args
                    .next()
                    .filter(|s| !s.starts_with("--") && !s.is_empty())
                    .ok_or_else(|| io::Error::other("--space requires a directory"))?;
                let mut path = PathBuf::from(path);
                // A bare Windows drive letter otherwise means its current directory.
                if cfg!(windows)
                    && path.as_os_str().len() == 2
                    && path.to_string_lossy().ends_with(':')
                {
                    path.push(r"\");
                }
                root = Some(path);
            }
            "--help" | "-h" => {
                println!("{HELP}");
                return Ok(());
            }
            _ => {
                return Err(io::Error::other(format!(
                    "unexpected argument {arg}\n{HELP}"
                )));
            }
        }
    }
    if (one_line || startup)
        && (demo
            || compact
            || full
            || json
            || layout.is_some()
            || root.is_some()
            || (one_line && startup))
    {
        return Err(io::Error::other("choose one output format"));
    }
    if demo {
        if compact
            || full
            || json
            || refresh
            || root.is_some()
            || since.is_some()
            || kind.is_some()
            || typical.is_some()
        {
            return Err(io::Error::other(
                "use --demo [STYLE] with only --no-color or --layout",
            ));
        }
        print!("{}", layouts::demo(layout, color));
        return Ok(());
    }
    if compact && (layout.is_some() || json || full || root.is_some()) {
        return Err(io::Error::other(
            "use --compact separately from --layout, --json, --full and --space",
        ));
    }
    if layout.is_some() && (json || full || root.is_some()) {
        return Err(io::Error::other(
            "--layout is for summaries. Omit --json, --full and --space.",
        ));
    }
    if let Some(path) = root {
        if full || refresh || since.is_some() || kind.is_some() || typical.is_some() {
            return Err(io::Error::other(
                "use --space separately from hardware and forecast options",
            ));
        }
        let scan = space::scan(&path)?;
        if json {
            println!("{}", serde_json::to_string_pretty(&scan)?);
        } else {
            scan.print();
        }
        return Ok(());
    }

    let cache = dirs::cache_dir().map(|p| p.join("computer_mummy"));
    let mut state: State = cache
        .as_ref()
        .and_then(|dir| fs::read(dir.join("state.json")).ok())
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default();
    let now = Utc::now().timestamp();
    if refresh
        || !state.hardware.as_ref().is_some_and(|h| {
            fresh(h.generated_at, now) && (!full || !cfg!(windows) || h.wear_source.is_some())
        })
    {
        let mut hardware = Hardware::probe(refresh || full);
        // Keep the last known DIMM inventory for the cheap daily report. A
        // subsequent --full still runs diagnostics because wear_source is absent.
        if !refresh
            && !full
            && let Some(old) = state.hardware.take()
            && old.cpu == hardware.cpu
            && old.host_name == hardware.host_name
        {
            hardware.memory_modules = old.memory_modules;
        }
        state.hardware = Some(hardware);
    }
    let current = Sample::measure();
    state
        .history
        .retain(|sample| sample.generated_at <= current.generated_at);
    let hardware = state.hardware.as_ref().unwrap();
    let forecast = forecast::estimate(hardware, &current, &state.history, since, today);
    let report = Report {
        hardware,
        replacement: forecast
            .age_years
            .map(|age| replacement::Plan::new(today, age, kind, typical)),
        forecast,
        current: &current,
        previous: state.history.last(),
    };
    if startup || one_line {
        println!("{}", summary::render(&report, color));
    }
    if json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else if full || compact {
        report.print(full, color, &state.history);
    } else if !one_line {
        let layout = layout.unwrap_or(layouts::Layout::Dashboard);
        print!("{}", layouts::live(&report, layout, color));
    }
    state.history.push(current);
    state
        .history
        .drain(..state.history.len().saturating_sub(HISTORY_LIMIT));
    if let Some(dir) = cache {
        let saved = fs::create_dir_all(&dir).and_then(|_| {
            let tmp = dir.join(format!("state-{}.tmp", std::process::id()));
            fs::write(&tmp, serde_json::to_vec(&state)?)?;
            fs::rename(tmp, dir.join("state.json"))
        });
        if let Err(err) = saved {
            eprintln!("Could not save sample: {err}");
        }
    }
    Ok(())
}

fn fresh(stamp: i64, now: i64) -> bool {
    (0..CACHE_SECONDS).contains(&now.saturating_sub(stamp))
}

#[derive(Default, Serialize, Deserialize)]
struct State {
    hardware: Option<Hardware>,
    history: Vec<Sample>,
}

#[derive(Serialize, Deserialize)]
struct Hardware {
    generated_at: i64,
    host_name: Option<String>,
    os: Option<String>,
    cpu: Option<String>,
    physical_cores: Option<usize>,
    lenovo_mfg_date: Option<String>,
    bios_release: Option<String>,
    windows_installed: Option<String>,
    wear_source: Option<String>,
    wear: Vec<Wear>,
    memory_modules: Option<Vec<MemoryModule>>,
    whea: Option<Whea>,
}

#[derive(Deserialize, Default)]
struct Diagnostics {
    wear: Vec<Wear>,
    memory_modules: Option<Vec<MemoryModule>>,
    whea: Option<Whea>,
}

#[derive(Serialize, Deserialize)]
struct MemoryModule {
    manufacturer: String,
    part_number: String,
    capacity_bytes: u64,
}

#[derive(Serialize, Deserialize)]
struct Whea {
    since: i64,
    events: u64,
}

#[derive(Serialize, Deserialize)]
struct Wear {
    device_id: String,
    percent: u8,
}

impl Hardware {
    fn probe(detailed: bool) -> Self {
        let mut system = System::new();
        system.refresh_cpu_list(CpuRefreshKind::nothing());
        let detailed = detailed && cfg!(windows);
        let diagnostics = if detailed {
            read_diagnostics()
        } else {
            Diagnostics::default()
        };
        Self {
            generated_at: Utc::now().timestamp(),
            host_name: System::host_name(),
            os: System::long_os_version(),
            cpu: system
                .cpus()
                .first()
                .map(|c| c.brand().trim().to_owned())
                .filter(|s| !s.is_empty()),
            physical_cores: System::physical_core_count(),
            lenovo_mfg_date: dates::lenovo_mfg_date(),
            bios_release: dates::read_bios_date().map(|d| d.to_string()),
            windows_installed: dates::read_install_date().map(|d| d.to_string()),
            wear_source: detailed.then(|| WEAR_SOURCE.into()),
            wear: diagnostics.wear,
            memory_modules: diagnostics.memory_modules,
            whea: diagnostics.whea,
        }
    }
}

#[cfg(windows)]
fn read_diagnostics() -> Diagnostics {
    use std::os::windows::process::CommandExt;
    let script = include_str!("diagnostics.ps1");
    let Some(root) = env::var_os("SystemRoot") else {
        return Diagnostics::default();
    };
    std::process::Command::new(
        PathBuf::from(root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe"),
    )
    .args(["-NoProfile", "-NonInteractive", "-Command", script])
    .creation_flags(0x08000000)
    .output()
    .ok()
    .filter(|o| o.status.success())
    .and_then(|o| serde_json::from_slice(&o.stdout).ok())
    .unwrap_or_default()
}

#[cfg(not(windows))]
fn read_diagnostics() -> Diagnostics {
    Diagnostics::default()
}

#[derive(Serialize, Deserialize)]
struct Sample {
    generated_at: i64,
    ram_used_bytes: u64,
    ram_total_bytes: u64,
    volumes: Vec<Volume>,
    #[cfg(windows)]
    #[serde(default)]
    nvme: Vec<nvme::Drive>,
}

#[derive(Serialize, Deserialize)]
struct Volume {
    mount: String,
    total_bytes: u64,
    free_bytes: u64,
    pagefile_bytes: Option<u64>,
    hiberfil_bytes: Option<u64>,
}

impl Sample {
    fn measure() -> Self {
        let mut system = System::new();
        system.refresh_memory();
        let disks =
            Disks::new_with_refreshed_list_specifics(DiskRefreshKind::nothing().with_storage());
        let mut volumes: Vec<_> = disks
            .list()
            .iter()
            .filter(|d| d.total_space() > 0)
            .map(|d| {
                let root = d.mount_point();
                let file_size = |name: &str| {
                    if cfg!(windows) {
                        fs::metadata(root.join(name)).ok().map(|m| m.len())
                    } else {
                        None
                    }
                };
                Volume {
                    mount: root.display().to_string(),
                    free_bytes: d.available_space(),
                    total_bytes: d.total_space(),
                    pagefile_bytes: file_size("pagefile.sys"),
                    hiberfil_bytes: file_size("hiberfil.sys"),
                }
            })
            .collect();
        volumes.sort_by(|a, b| a.mount.cmp(&b.mount));
        Self {
            generated_at: Utc::now().timestamp(),
            ram_used_bytes: system.used_memory(),
            ram_total_bytes: system.total_memory(),
            #[cfg(windows)]
            nvme: nvme::read(&volumes),
            volumes,
        }
    }
}

impl Volume {
    fn nearly_full(&self) -> bool {
        self.free_bytes < self.total_bytes.div_ceil(10)
    }
    fn label(&self) -> &str {
        self.mount.strip_suffix('\\').unwrap_or(&self.mount)
    }
    fn changes(&self, previous: Option<&Sample>) -> Option<(f64, Option<f64>)> {
        let old = previous.and_then(|s| {
            s.volumes
                .iter()
                .find(|v| v.mount == self.mount && v.total_bytes == self.total_bytes)
        })?;
        if self.free_bytes.abs_diff(old.free_bytes) < GIB {
            return None;
        }
        let page = self
            .pagefile_bytes
            .zip(old.pagefile_bytes)
            .filter(|(n, p)| n.abs_diff(*p) >= GIB)
            .map(|(n, p)| gib(n) - gib(p));
        Some((gib(self.free_bytes) - gib(old.free_bytes), page))
    }
    fn change(&self, previous: Option<&Sample>) -> String {
        let Some((free, page)) = self.changes(previous) else {
            return String::new();
        };
        let mut change = format!(" · {free:+.1} GiB free since last run");
        if let Some(delta) = page {
            change.push_str(&format!(" · page file {delta:+.1} GiB"));
        }
        change
    }
}

#[derive(Serialize)]
struct Report<'a> {
    hardware: &'a Hardware,
    replacement: Option<replacement::Plan>,
    forecast: forecast::Forecast,
    current: &'a Sample,
    previous: Option<&'a Sample>,
}

fn gib(bytes: u64) -> f64 {
    bytes as f64 / GIB as f64
}

fn timestamp(seconds: i64) -> String {
    DateTime::from_timestamp(seconds, 0)
        .map(|t| {
            t.with_timezone(&Local)
                .format("%Y-%m-%d %H:%M:%S")
                .to_string()
        })
        .unwrap_or_else(|| "unknown".into())
}

impl Report<'_> {
    fn print(&self, full: bool, color: bool, history: &[Sample]) {
        let hw = self.hardware;
        let now = self.current;
        println!("{}", style("💀 Computer Mummy", "1;35", color));
        for alert in &self.forecast.alerts {
            println!("! {alert}");
        }
        if let Some(plan) = &self.replacement {
            plan.print(full);
            self.forecast.print_age();
        } else {
            println!(
                "Use --since YYYY-MM-DD to estimate a replacement date from the purchase date."
            );
        }
        if now.volumes.is_empty() {
            println!("Volume capacity unavailable");
        }
        for v in &now.volumes {
            let warning = if v.nearly_full() {
                style(" nearly full ·", "1;31", color)
            } else {
                String::new()
            };
            println!(
                "{}{} {:.1} GiB free of {:.1} GiB{}",
                v.label(),
                warning,
                gib(v.free_bytes),
                gib(v.total_bytes),
                v.change(self.previous)
            );
        }
        #[cfg(windows)]
        for drive in &now.nvme {
            drive.print(full);
        }
        #[cfg(windows)]
        let native = !now.nvme.is_empty();
        #[cfg(not(windows))]
        let native = false;
        for w in &hw.wear {
            #[cfg(windows)]
            if now.nvme.iter().any(|d| d.number.to_string() == w.device_id) {
                continue;
            }
            println!(
                "Physical device {} wear: {}% ({WEAR_SOURCE})",
                w.device_id, w.percent
            );
        }
        if full && !native && hw.wear.is_empty() {
            println!(
                "No drive wear reading returned. Some controllers or Windows permissions restrict SMART access."
            );
        }
        if !full {
            println!("{}", self.forecast.note);
            return;
        }
        println!(
            "\n{} · {} · hardware checked {}",
            hw.host_name.as_deref().unwrap_or("Unknown host"),
            hw.os.as_deref().unwrap_or("Unknown OS"),
            timestamp(hw.generated_at)
        );
        println!(
            "{} · {} physical cores",
            hw.cpu.as_deref().unwrap_or("Unknown CPU"),
            hw.physical_cores
                .map(|n| n.to_string())
                .unwrap_or_else(|| "unknown".into())
        );
        println!(
            "RAM: {:.1} of {:.1} GiB in use",
            gib(now.ram_used_bytes),
            gib(now.ram_total_bytes)
        );
        for module in hw.memory_modules.iter().flatten() {
            println!(
                "  {:.0} GiB · {} {}",
                gib(module.capacity_bytes),
                module.manufacturer,
                module.part_number
            );
        }
        if let Some(log) = &hw.whea {
            println!(
                "Windows hardware log: {} WHEA events since {} (at hardware check)",
                log.events,
                timestamp(log.since)
            );
        }
        for v in &now.volumes {
            if let Some(n) = v.pagefile_bytes {
                println!("{} pagefile.sys: {:.1} GiB allocated", v.label(), gib(n));
            }
            if let Some(n) = v.hiberfil_bytes {
                println!("{} hiberfil.sys: {:.1} GiB", v.label(), gib(n));
            }
        }
        println!("\nRecent observations (GiB)");
        for sample in history.iter().rev().take(5).rev().chain([now]) {
            print!("{}", timestamp(sample.generated_at));
            for v in &sample.volumes {
                print!("  {} {:.1} free", v.label(), gib(v.free_bytes));
                if let Some(n) = v.pagefile_bytes {
                    print!(" / {:.1} page file", gib(n));
                }
            }
            println!("  {:.1} RAM used", gib(sample.ram_used_bytes));
        }
        self.forecast.print_details();
    }
}

fn style(text: &str, code: &str, enabled: bool) -> String {
    if enabled {
        format!("\u{1b}[{code}m{text}\u{1b}[0m")
    } else {
        text.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cache_excludes_future_and_expired_readings() {
        assert!(fresh(0, CACHE_SECONDS - 1));
        assert!(!fresh(1, 0));
        assert!(!fresh(0, CACHE_SECONDS));
    }
    #[test]
    fn displays_opposite_free_space_and_page_file_changes() {
        let mut sample = Sample {
            generated_at: 0,
            ram_used_bytes: 0,
            ram_total_bytes: 0,
            volumes: vec![],
            #[cfg(windows)]
            nvme: vec![],
        };
        let mut v = Volume {
            mount: r"C:\".into(),
            total_bytes: 100 * GIB,
            free_bytes: 5 * GIB,
            pagefile_bytes: Some(50 * GIB),
            hiberfil_bytes: None,
        };
        assert_eq!(v.change(None), "");
        sample.volumes.push(Volume {
            free_bytes: 37 * GIB,
            pagefile_bytes: Some(18 * GIB),
            mount: v.mount.clone(),
            ..v
        });
        assert_eq!(
            v.change(Some(&sample)),
            " · -32.0 GiB free since last run · page file +32.0 GiB"
        );
        v.total_bytes += GIB;
        assert_eq!(v.change(Some(&sample)), "");
    }
    #[test]
    fn warning_is_below_ten_percent_free() {
        let mut v = Volume {
            mount: r"C:\".into(),
            total_bytes: 100,
            free_bytes: 10,
            pagefile_bytes: None,
            hiberfil_bytes: None,
        };
        assert!(!v.nearly_full());
        v.free_bytes = 9;
        assert!(v.nearly_full());
        assert_eq!(v.label(), "C:");
    }
}
