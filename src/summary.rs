//! A single cached line for later Git Bash sessions.
use super::{Report, Sample, gib, replacement::Plan, style, timestamp};

const LIMIT: usize = 120;

pub(super) fn render(report: &Report<'_>, color: bool) -> String {
    let wear = report.hardware.wear.iter().map(|w| w.percent);
    #[cfg(windows)]
    let wear = wear.chain(
        report
            .current
            .nvme
            .iter()
            .map(|d| d.smart.endurance_used_percent),
    );
    format_line(
        report.current,
        report.replacement.as_ref(),
        report.forecast.alerts.len(),
        wear.max(),
        color,
    )
}

fn format_line(
    now: &Sample,
    plan: Option<&Plan>,
    alerts: usize,
    wear: Option<u8>,
    color: bool,
) -> String {
    let stamp = timestamp(now.generated_at);
    let time = stamp.get(11..16).unwrap_or("--:--");
    let low = now.volumes.iter().any(|v| v.nearly_full());
    let tone = if alerts > 0 || low { "1;31" } else { "1;36" };
    let mut line = style(&format!("💀 {time}"), tone, color);

    // Count even UTF-8 bytes and color escapes. Keep whole fields and their units.
    let mut add = |field: &str| {
        if line.len() + 3 + field.len() <= LIMIT {
            line.push_str(" | ");
            line.push_str(field);
        }
    };
    if alerts > 0 {
        add("! Hardware alert (--full)");
    }
    let volume_field = |v: &super::Volume| {
        let label = v.label();
        let label = if label.is_empty() || label.len() > 12 || label.contains(char::is_control) {
            "Disk"
        } else {
            label
        };
        let flag = if v.nearly_full() { "LOW " } else { "" };
        format!("{flag}{label} {:.1} GiB free", gib(v.free_bytes))
    };
    for v in now.volumes.iter().filter(|v| v.nearly_full()) {
        add(&volume_field(v));
    }
    if let Some(plan) = plan {
        let (_, median, _, left) = plan.summary();
        add(&format!("Replace ~{median} ({left} left)"));
    } else {
        add("Age missing (--since)");
    }
    for v in now.volumes.iter().filter(|v| !v.nearly_full()) {
        add(&volume_field(v));
    }
    if let Some(percent) = wear {
        add(&format!("Drive wear {percent}%"));
    }
    if now.ram_total_bytes > 0 {
        add(&format!(
            "RAM {:.0}%",
            100. * now.ram_used_bytes as f64 / now.ram_total_bytes as f64
        ));
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GIB, Volume, replacement::Kind};
    use chrono::NaiveDate;

    fn sample() -> Sample {
        Sample {
            generated_at: 0,
            ram_used_bytes: 12 * GIB,
            ram_total_bytes: 32 * GIB,
            volumes: vec![],
            #[cfg(windows)]
            nvme: vec![],
        }
    }

    fn volume(mount: &str, free: u64) -> Volume {
        Volume {
            mount: mount.into(),
            total_bytes: 500 * GIB,
            free_bytes: free * GIB,
            pagefile_bytes: None,
            hiberfil_bytes: None,
        }
    }

    #[test]
    fn typical_summary_keeps_the_date_and_both_volumes() {
        let mut now = sample();
        now.volumes = vec![volume("C:", 51), volume("E:", 195)];
        let plan = Plan::new(
            NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
            7.75,
            Some(Kind::Laptop),
            None,
        );
        for color in [false, true] {
            let line = format_line(&now, Some(&plan), 0, Some(5), color);
            assert!(line.len() <= 120);
            assert!(line.contains("Replace ~Dec 2028 (2 years left)"));
            assert!(line.contains("C: 51.0 GiB free | E: 195.0 GiB free"));
            assert_eq!(line.contains('\x1b'), color);
        }
    }

    #[test]
    fn alerts_and_low_volumes_win_when_space_is_tight() {
        let mut now = sample();
        now.volumes = (0..100)
            .map(|i| volume(&format!("data-{i}"), 100))
            .collect();
        now.volumes.push(volume("Z:", 1));
        now.volumes.push(volume("a\nb", 2));
        let line = format_line(&now, None, 1, Some(99), true);
        assert!(line.len() <= 120);
        assert_eq!(line.lines().count(), 1);
        assert!(
            line.contains(
                "! Hardware alert (--full) | LOW Z: 1.0 GiB free | LOW Disk 2.0 GiB free"
            )
        );
        assert!(line.contains("Age missing"));
    }
}
