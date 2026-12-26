//! Opt-in daily summaries. Demos and live reports share every renderer.
use super::{
    GIB, Report, Sample, Volume, gib,
    replacement::{Kind, Plan},
    style,
};
use chrono::NaiveDate;
use std::io;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Layout {
    Dashboard,
    Ledger,
    Timeline,
    Watchlist,
    Memento,
}

const STYLES: [(Layout, &str); 5] = [
    (Layout::Dashboard, "dashboard"),
    (Layout::Ledger, "ledger"),
    (Layout::Timeline, "timeline"),
    (Layout::Watchlist, "watchlist"),
    (Layout::Memento, "memento"),
];

impl Layout {
    pub fn parse(value: &str) -> io::Result<Self> {
        STYLES
            .iter()
            .enumerate()
            .find_map(|(i, &(layout, name))| {
                (value == name || value == (i + 1).to_string()).then_some(layout)
            })
            .ok_or_else(|| {
                io::Error::other(
                    "choose 1 dashboard, 2 ledger, 3 timeline, 4 watchlist or 5 memento",
                )
            })
    }
}

const TITLE: &str = "1;36";
const KEY: &str = "1;33";
const OK: &str = "1;32";
const BAD: &str = "1;31";
const MUTED: &str = "90";
const RULE: &str = "──────────────────────────────────────────────────────────────────";

struct View<'a> {
    plan: Option<&'a Plan>,
    age: Option<f64>,
    basis: &'a str,
    now: &'a Sample,
    previous: Option<&'a Sample>,
    drives: Vec<String>,
    alerts: &'a [String],
    color: bool,
}

fn smart(volumes: &str, wear: u8, errors: u128, warning: u8, color: bool) -> String {
    let status = if warning != 0 {
        style(&format!("CRITICAL {warning:#04x}"), BAD, color)
    } else {
        style("no critical warnings", OK, color)
    };
    let errors = style(
        &format!("{errors} media errors"),
        if errors > 0 { BAD } else { OK },
        color,
    );
    let wear = style(
        &format!("{wear}% endurance used"),
        if wear >= 100 { BAD } else { KEY },
        color,
    );
    format!("NVMe {volumes}   {wear}   {errors}   {status}")
}

pub fn live(report: &Report<'_>, layout: Layout, color: bool) -> String {
    let mut drives = Vec::new();
    #[cfg(windows)]
    for d in &report.current.nvme {
        let s = &d.smart;
        drives.push(smart(
            &d.volumes.join(" "),
            s.endurance_used_percent,
            s.media_errors,
            s.critical_warning,
            color,
        ));
    }
    for wear in &report.hardware.wear {
        #[cfg(windows)]
        if report
            .current
            .nvme
            .iter()
            .any(|d| d.number.to_string() == wear.device_id)
        {
            continue;
        }
        drives.push(format!(
            "Disk {}   {}% worn   Windows wear counter",
            wear.device_id, wear.percent
        ));
    }
    View {
        plan: report.replacement.as_ref(),
        age: report.forecast.age_years,
        basis: &report.forecast.age_basis,
        now: report.current,
        previous: report.previous,
        drives,
        alerts: &report.forecast.alerts,
        color,
    }
    .render(layout, false)
}

pub fn demo(selected: Option<Layout>, color: bool) -> String {
    // No local clock, hardware, history or shell cache is needed for these numbers.
    let date = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
    let age = 7.75;
    let plan = Plan::new(date, age, Some(Kind::Laptop), None);
    let sample = |c: u64, e: u64, page: u64| Sample {
        generated_at: 0,
        ram_used_bytes: 12 * GIB,
        ram_total_bytes: 32 * GIB,
        volumes: vec![
            Volume {
                mount: "C:".into(),
                total_bytes: 465 * GIB,
                free_bytes: c * GIB,
                pagefile_bytes: Some(page * GIB),
                hiberfil_bytes: None,
            },
            Volume {
                mount: "E:".into(),
                total_bytes: 500 * GIB,
                free_bytes: e * GIB,
                pagefile_bytes: None,
                hiberfil_bytes: None,
            },
        ],
        #[cfg(windows)]
        nvme: vec![],
    };
    let view = View {
        plan: Some(&plan),
        age: Some(age),
        basis: "Built 2019-04-01 (factory record)",
        now: &sample(40, 204, 12),
        previous: Some(&sample(52, 201, 8)),
        drives: vec![smart("C: E:", 5, 0, 0, color)],
        alerts: &[],
        color,
    };
    STYLES
        .iter()
        .filter(|(layout, _)| selected.is_none_or(|s| s == *layout))
        .map(|&(layout, _)| view.render(layout, true))
        .collect::<Vec<_>>()
        .join("\n")
}

fn meter(fraction: f64) -> String {
    let filled = (fraction.clamp(0., 1.) * 14.).round() as usize;
    format!("{}{}", "█".repeat(filled), "░".repeat(14 - filled))
}

impl View<'_> {
    fn paint(&self, s: &str, code: &str) -> String {
        style(s, code, self.color)
    }

    fn storage(&self, layout: Layout) -> Vec<String> {
        let mut lines = Vec::new();
        if layout == Layout::Ledger {
            lines.push(self.paint(
                "  Volume   Free GiB   Size GiB   Free %   Δ free GiB   Status",
                TITLE,
            ));
        }
        if self.now.volumes.is_empty() {
            lines.push("  No volume readings".into());
        }
        for v in &self.now.volumes {
            let label = v.label();
            let free = gib(v.free_bytes);
            let total = gib(v.total_bytes);
            let ratio = free / gib(v.total_bytes.max(1));
            let low = v.nearly_full();
            let code = if low { BAD } else { OK };
            let status = self.paint(
                if low {
                    "LOW"
                } else if layout == Layout::Watchlist {
                    "OK "
                } else {
                    "OK"
                },
                code,
            );
            let changes = v.changes(self.previous);
            let delta = match changes {
                Some((d, _)) => self.paint(&format!("{d:>+7.1}"), if d < 0. { KEY } else { OK }),
                None => "      —".into(),
            };
            let pct = format!("{:>5.1}%", ratio * 100.);
            let bar = self.paint(&meter(ratio), code);
            let row = match layout {
                Layout::Ledger => format!(
                    "  {label:<7}  {free:>8.1}   {total:>8.1}   {pct:>6}      {delta}   {status}"
                ),
                Layout::Watchlist => format!(
                    "  {status}  {label}   {free:>6.1} of {total:>6.1} GiB free   {pct}   {delta} GiB"
                ),
                Layout::Timeline => format!(
                    "  {label:<3} {bar}  {pct} free   {free:>6.1}/{total:.1} GiB   {status}"
                ),
                _ => format!(
                    "  {label:<3} {bar}  {free:>6.1}/{total:.1} GiB   {delta} GiB   {status}"
                ),
            };
            lines.push(row);
            if let Some((d, page)) = changes {
                let page = page.map(|n| format!("page file {n:+.1} GiB"));
                if layout == Layout::Timeline {
                    let extra = page.map(|p| format!("   ·   {p}")).unwrap_or_default();
                    lines.push(format!("      Change in free space {d:+.1} GiB{extra}"));
                } else if let Some(page) = page {
                    lines.push(format!("      ↳ {page} since last run"));
                }
            }
        }
        lines
    }

    fn render(&self, layout: Layout, demo: bool) -> String {
        let (index, (_, name)) = STYLES
            .iter()
            .enumerate()
            .find(|(_, (s, _))| *s == layout)
            .unwrap();
        let title = self.paint("💀 Computer Mummy", "1;35");
        let heading = |s: &str| self.paint(s, TITLE);
        let rule = self.paint(RULE, MUTED);
        let mut lines = vec![if demo {
            format!(
                "{title}     {}    {}",
                heading(&format!("{} / 5   {}", index + 1, name.to_uppercase())),
                self.paint("SAMPLE DATA", KEY)
            )
        } else {
            format!("{title}     {}", heading(&name.to_uppercase()))
        }];
        for alert in self.alerts {
            lines.push(self.paint(&format!("! {alert}"), BAD));
        }

        let age = match self.age {
            Some(n) => format!("{n:.1} years old   ·   {}", self.basis),
            None => "Age missing   ·   Try --since YYYY-MM-DD".into(),
        };
        let ram = format!(
            "RAM   {:.1} of {:.1} GiB in use",
            gib(self.now.ram_used_bytes),
            gib(self.now.ram_total_bytes)
        );
        let storage = self.storage(layout);
        let mut health: Vec<_> = self.drives.iter().map(|d| format!("  {d}")).collect();
        if health.is_empty() {
            health.push("  No SSD reading   ·   Try --refresh --full".into());
        }
        let (early, median, late, left) = self
            .plan
            .map(Plan::summary)
            .unwrap_or_else(|| ("—".into(), "—".into(), "—".into(), "—".into()));
        let values = |date: &str, duration: &str, code| {
            format!(
                "│  {}│  {}│",
                self.paint(&format!("{date:<30}"), code),
                self.paint(&format!("{duration:<29}"), code)
            )
        };
        let tiles = values(&median, &left, KEY);
        let median = self.paint(&median, KEY);
        let left = self.paint(&left, KEY);
        let window = format!("{early}  →  {late}");
        let disk_title = heading("FREE SPACE                              Δ since last run");
        match layout {
            Layout::Dashboard => {
                lines.extend([
                    "╭────────────────────────────────┬───────────────────────────────╮".into(),
                    values("REPLACE AROUND *", "MEDIAN TIME LEFT", TITLE),
                    tiles,
                    "╰────────────────────────────────┴───────────────────────────────╯".into(),
                    format!("  Middle 50%           {window}"),
                    format!("  {age}"),
                    String::new(),
                    format!("  {disk_title}"),
                ]);
                lines.extend(storage);
                lines.extend([String::new(), format!("  {}", heading("HARDWARE"))]);
                lines.extend(health);
                lines.extend([format!("  {ram}"), rule]);
            }
            Layout::Ledger => {
                lines.extend([
                    rule.clone(),
                    format!("  {}   {age}", heading("Age     ")),
                    format!(
                        "  {}   {median}   ·   {left} median time left",
                        heading("Replace*")
                    ),
                    format!("  {}   {window}", heading("Mid 50% ")),
                    rule.clone(),
                ]);
                lines.extend(storage);
                lines.extend([rule.clone(), format!("  {ram}")]);
                lines.extend(health);
                lines.push(rule);
            }
            Layout::Timeline => {
                lines.extend([
                    String::new(),
                    heading("  REPLACEMENT TIMELINE *"),
                    format!("  │  Today      {age}"),
                    format!("  ├  {early:<9}  25% replaced"),
                    format!("  ●  {median}   Median   ·   {left} left"),
                    format!("  └  {late:<9}  75% replaced"),
                    String::new(),
                    heading("  FREE SPACE   /   changes since last run"),
                ]);
                lines.extend(storage);
                lines.push(String::new());
                lines.extend(health);
                lines.push(format!("  {ram}"));
            }
            Layout::Watchlist => {
                let low: Vec<_> = self
                    .now
                    .volumes
                    .iter()
                    .filter(|v| v.nearly_full())
                    .map(Volume::label)
                    .collect();
                let focus = if low.is_empty() {
                    heading("STORAGE   /   changes since last run")
                } else {
                    self.paint(
                        &format!(
                            "!  Below 10% free   {}   ·   changes since last run",
                            low.join(" ")
                        ),
                        BAD,
                    )
                };
                lines.extend([String::new(), focus]);
                lines.extend(storage);
                if let Some(first) = low.first() {
                    lines.push(format!("  Investigate   computer_mummy --space {first}"));
                }
                lines.extend([String::new(), heading("HARDWARE")]);
                lines.extend(health);
                lines.extend([
                    format!("  {ram}"),
                    String::new(),
                    heading("REPLACEMENT *"),
                    format!("  Plan for {median}   ·   {left} median time left"),
                    format!("  Middle 50%   {window}"),
                    format!("  {age}"),
                ]);
            }
            Layout::Memento => {
                let ink = |s: &str| self.paint(s, "1;35");
                lines.extend([
                    String::new(),
                    format!("  {}    {}", ink(" ▄██████▄ "), heading("MEMENTO MORI")),
                    format!("  {}    {left} of service left (median)", ink("██████████")),
                    format!("  {}    Plan for {median} *", ink("█  ████  █")),
                    format!("  {}    Middle 50%   {window}", ink("▀███  ███▀")),
                    format!("  {}    {age}", ink("  ▀█▀▀█▀  ")),
                    String::new(),
                    format!("  {disk_title}"),
                ]);
                lines.extend(storage);
                lines.push(String::new());
                lines.extend(health);
                lines.push(format!("  {ram}"));
            }
        }
        lines.push(self.paint(
            "  * Rough planning estimate. Hardware may fail sooner or last longer.",
            MUTED,
        ));
        lines.push(String::new());
        lines.join("\n")
    }
}
