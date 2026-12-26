//! Conditional survival of the installed components. See README for the source
//! populations, the time-scale assumption and the shared Gamma prior.
use super::{Hardware, Sample};
use chrono::NaiveDate;
use serde::Serialize;
use std::io;

const NOTE: &str = "* Rough estimates from other fleets and assumed ages. No warranty.";
const HORIZONS: [f64; 3] = [1., 3., 5.];

#[derive(Clone, Copy, Serialize)]
struct Baseline {
    source: &'static str,
    url: &'static str,
    assumed_first_year_probability: f64,
}

const PUGET_2024: &str =
    "https://www.pugetsystems.com/labs/articles/puget-systems-most-reliable-hardware-of-2024/";
const BOARD: Baseline = Baseline {
    source: "Puget 2024 board field",
    url: PUGET_2024,
    assumed_first_year_probability: 0.01,
};
const CPU: Baseline = Baseline {
    source: "Puget 2016 Core field",
    url: "https://www.pugetsystems.com/labs/articles/most-reliable-pc-hardware-of-2016-872/",
    assumed_first_year_probability: 0.0034,
};
const RAM: Baseline = Baseline {
    source: "Puget 2024 RAM field",
    url: PUGET_2024,
    assumed_first_year_probability: 0.0016,
};
#[cfg(windows)]
const SSD: Baseline = Baseline {
    source: "Backblaze 2022 SSD AFR",
    url: "https://www.backblaze.com/blog/ssd-edition-2022-drive-stats-review/",
    assumed_first_year_probability: 0.0089,
};

#[derive(Serialize)]
struct Part {
    name: String,
    age_years: f64,
    baseline: Baseline,
    failure_probability: [f64; 3],
}

impl Part {
    fn new(name: impl Into<String>, age_years: f64, baseline: Baseline) -> Self {
        Self {
            name: name.into(),
            age_years,
            baseline,
            failure_probability: [0.; 3],
        }
    }
    fn hazard(&self, years_ahead: f64, shape: f64) -> f64 {
        odds(self.baseline.assumed_first_year_probability)
            * (self.age_years + years_ahead).powf(shape)
    }
}

#[derive(Serialize)]
pub struct Forecast {
    horizons_years: [f64; 3],
    any_failure_probability: [f64; 3],
    median_years_to_first_failure: f64,
    components: Vec<Part>,
    age_basis: String,
    shape: f64,
    posterior_mean_frailty: f64,
    alerts: Vec<String>,
    confidence: &'static str,
    note: &'static str,
}

fn odds(p: f64) -> f64 {
    p / (1. - p)
}

// SquareTrade (2009), figure 1, malfunction only: 4.7% by year 1,
// 20.4% by year 3. Match the change in odds, not the all-laptop rate.
fn aging_shape() -> f64 {
    (odds(0.204) / odds(0.047)).ln() / 3f64.ln()
}

fn fit(mut parts: Vec<Part>, age_basis: String, alerts: Vec<String>) -> Forecast {
    let shape = aging_shape();
    // Conditional on shared frailty z, S(t|z) = exp(-z * sum H_i(t)).
    // Gamma(shape=1, rate=1) updated with zero failures and all exposure to date.
    let exposure = parts.iter().map(|p| p.hazard(0., shape)).sum::<f64>();
    let rate = 1. + exposure;
    let risk = |delta: f64| delta / (rate + delta);
    for p in &mut parts {
        p.failure_probability = HORIZONS.map(|t| risk(p.hazard(t, shape) - p.hazard(0., shape)));
    }
    // Integrate over the same posterior for all components together. Multiplying
    // marginal survival probabilities would ignore the shared frailty.
    let combined = |t: f64| {
        risk(
            parts
                .iter()
                .map(|p| p.hazard(t, shape) - p.hazard(0., shape))
                .sum(),
        )
    };
    let mut hi = 1.;
    while combined(hi) < 0.5 {
        hi *= 2.;
    }
    let mut lo = 0.;
    for _ in 0..48 {
        let mid = (lo + hi) * 0.5;
        if combined(mid) < 0.5 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Forecast {
        horizons_years: HORIZONS,
        any_failure_probability: HORIZONS.map(combined),
        median_years_to_first_failure: hi,
        components: parts,
        age_basis,
        shape,
        posterior_mean_frailty: rate.recip(),
        alerts,
        confidence: "low",
        note: NOTE,
    }
}

pub fn service_date(s: &str, today: NaiveDate) -> io::Result<NaiveDate> {
    s.parse::<NaiveDate>()
        .ok()
        .filter(|d| *d <= today && s.len() == 10)
        .ok_or_else(|| io::Error::other("--since needs a valid, non-future YYYY-MM-DD"))
}

fn years(date: NaiveDate, today: NaiveDate) -> f64 {
    (today - date).num_days().max(0) as f64 / 365.2425
}

fn platform_age(
    cpu: Option<&str>,
    bios: Option<&str>,
    since: Option<NaiveDate>,
    today: NaiveDate,
) -> (f64, String) {
    if let Some(date) = since {
        return (
            years(date, today),
            format!("in service since {date} (--since)"),
        );
    }
    let bios = bios
        .and_then(|s| s.parse::<NaiveDate>().ok())
        .filter(|d| *d <= today);
    // Intel ARK launch quarter. Midpoint of the quarter is a design-date proxy.
    let coffee_lake = cpu
        .unwrap_or_default()
        .split_whitespace()
        .any(|word| matches!(word, "i7-8750H" | "i5-8300H"));
    let launch = NaiveDate::from_ymd_opt(2018, 5, 16).unwrap();
    if coffee_lake && launch <= today {
        if let Some(date) = bios.filter(|d| *d >= launch) {
            return (
                (years(launch, today) + years(date, today)) / 2.,
                format!("midpoint of CPU launch (Intel Q2 2018) and BIOS release ({date})"),
            );
        }
        return (years(launch, today), "CPU launch (Intel Q2 2018)".into());
    }
    match bios {
        Some(date) => (years(date, today), format!("BIOS release ({date})")),
        None => (0., "no age evidence, using first-year rates".into()),
    }
}

pub fn estimate(
    hw: &Hardware,
    current: &Sample,
    history: &[Sample],
    since: Option<NaiveDate>,
    today: NaiveDate,
) -> Forecast {
    let (age, mut basis) =
        platform_age(hw.cpu.as_deref(), hw.bios_release.as_deref(), since, today);
    let mut parts = vec![Part::new("Board", age, BOARD), Part::new("CPU", age, CPU)];
    let mut alerts = vec![];
    let modules = hw.memory_modules.as_deref().unwrap_or_default();
    if modules.is_empty() {
        parts.push(Part::new("RAM", age, RAM));
        basis.push_str(", assuming one RAM module");
    } else {
        for (i, module) in modules.iter().enumerate() {
            let ram_age = if since.is_none() && module.part_number == "M471A4G43MB1-CTD" {
                age.min(years(NaiveDate::from_ymd_opt(2018, 5, 1).unwrap(), today))
            } else {
                age
            };
            parts.push(Part::new(format!("RAM {}", i + 1), ram_age, RAM));
        }
    }
    if let Some(log) = &hw.whea
        && log.events > 0
    {
        alerts.push(format!(
            "{} WHEA events recorded. Check the System log for the affected device.",
            log.events
        ));
    }
    #[cfg(windows)]
    for d in &current.nvme {
        let s = &d.smart;
        let name = format!("SSD {}", d.number);
        let powered = s.power_on_hours as f64 / (24. * 365.2425);
        let age = if since.is_none()
            && powered <= years(NaiveDate::from_ymd_opt(1970, 1, 1).unwrap(), today)
        {
            age.max(powered)
        } else {
            age
        };
        parts.push(Part::new(&name, age, SSD));
        let previous = history
            .iter()
            .rev()
            .flat_map(|sample| &sample.nvme)
            .find(|old| {
                old.number == d.number
                    && old.model == d.model
                    && old.smart.power_on_hours <= s.power_on_hours
            });
        if s.critical_warning != 0
            || s.available_spare_percent < s.spare_threshold_percent
            || s.endurance_used_percent >= 100
        {
            alerts.push(format!("{name} SMART warning or endurance threshold reached. Check the drive and backups now."));
        }
        if s.media_errors > 0 {
            let increased = previous.is_some_and(|old| old.smart.media_errors < s.media_errors);
            alerts.push(if increased {
                format!("{name} media errors increased since the last reading. Verify backups now.")
            } else {
                format!("{name} has recorded media errors. Verify backups.")
            });
        }
    }
    #[cfg(not(windows))]
    let _ = (current, history);
    fit(parts, basis, alerts)
}

impl Forecast {
    pub fn print(&self, full: bool) {
        for alert in &self.alerts {
            println!("! {alert}");
        }
        if full {
            println!("\nEstimated chance of failure* · low confidence");
            println!("Component     Age       1 yr    3 yr    5 yr   Baseline");
            for part in &self.components {
                let [one, three, five] = part.failure_probability.map(|v| 100. * v);
                println!(
                    "{:<11} {:>4.1} y  {:>6.1}% {:>6.1}% {:>6.1}%   {:.2}% {}",
                    part.name,
                    part.age_years,
                    one,
                    three,
                    five,
                    part.baseline.assumed_first_year_probability * 100.,
                    part.baseline.source
                );
            }
            println!("Age basis: {}", self.age_basis);
            println!(
                "Surviving to today lowers the model's expected failure rate by {:.0}% at this age.",
                100. * (1. - self.posterior_mean_frailty)
            );
        }
        let [one, three, five] = self.any_failure_probability.map(|v| 100. * v);
        let coverage = if self.components.iter().any(|p| p.name.starts_with("SSD ")) {
            "Board, CPU, RAM or SSD"
        } else {
            "Board, CPU or RAM"
        };
        println!("{coverage} failure* · 1 yr {one:.0}% · 3 yr {three:.0}% · 5 yr {five:.0}%");
        println!(
            "Median time to first failure* · ~{:.0} years from today",
            self.median_years_to_first_failure
        );
        println!("{}", self.note);
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-10, "{a} != {b}");
    }

    #[test]
    fn recovers_both_squaretrade_calibration_points() {
        let input = Baseline {
            assumed_first_year_probability: 0.047,
            ..BOARD
        };
        let report = fit(vec![Part::new("Laptop", 0., input)], String::new(), vec![]);
        close(report.any_failure_probability[0], 0.047);
        close(report.any_failure_probability[1], 0.204);
        close(report.posterior_mean_frailty, 1.);
    }

    #[test]
    fn conditional_risk_is_one_minus_survival_ratio() {
        let shape = aging_shape();
        let age = 8.;
        let cohort_survival = |t: f64| 1. / (1. + odds(0.01) * t.powf(shape));
        let report = fit(vec![Part::new("Board", age, BOARD)], String::new(), vec![]);
        for (t, risk) in HORIZONS.into_iter().zip(report.any_failure_probability) {
            close(risk, 1. - cohort_survival(age + t) / cohort_survival(age));
        }
        close(
            cohort_survival(age + report.median_years_to_first_failure) / cohort_survival(age),
            0.5,
        );
        assert!(report.posterior_mean_frailty < 1.);
        let increment = odds(0.01) * ((age + 1.).powf(shape) - age.powf(shape));
        assert!(report.any_failure_probability[0] < increment / (1. + increment));
    }

    #[test]
    fn combined_risk_is_monotone_and_bounded_by_the_union_bound() {
        for age in [0., 2., 8., 20.] {
            let report = fit(
                vec![Part::new("Board", age, BOARD), Part::new("RAM", age, RAM)],
                String::new(),
                vec![],
            );
            let mut last = 0.;
            for (i, risk) in report.any_failure_probability.into_iter().enumerate() {
                assert!(risk > last && risk < 1.);
                assert!(risk >= report.components[0].failure_probability[i]);
                assert!(
                    risk <= report
                        .components
                        .iter()
                        .map(|p| p.failure_probability[i])
                        .sum::<f64>()
                );
                last = risk;
            }
        }
    }

    #[test]
    fn service_date_overrides_proxies_and_rejects_future_values() {
        let now = NaiveDate::from_ymd_opt(2026, 12, 26).unwrap();
        let cpu = Some("Intel(R) Core(TM) i7-8750H CPU @ 2.20GHz");
        let bios = Some("2020-11-12");
        let age = platform_age(cpu, bios, None, now).0;
        assert!((7.3..7.5).contains(&age));
        assert!(service_date("2026-12-27", now).is_err());
        assert!(service_date("2025-02-29", now).is_err());
        let since = service_date("2024-12-26", now).unwrap();
        close(platform_age(cpu, bios, Some(since), now).0, 730. / 365.2425);
        close(platform_age(None, None, None, now).0, 0.);
    }

    #[cfg(windows)]
    #[test]
    fn samples_do_not_multiply_survival_evidence_and_new_media_errors_trigger_an_alert() {
        let hw: Hardware = serde_json::from_value(serde_json::json!({
            "generated_at":0,"wear":[],"bios_release":"2019-01-01"
        }))
        .unwrap();
        let sample = |errors: u64| -> Sample {
            serde_json::from_value(serde_json::json!({
                "generated_at":0,"ram_used_bytes":0,"ram_total_bytes":0,"volumes":[],
                "nvme":[{"number":0,"model":"test","volumes":["C:","E:"],"smart":{
                    "power_on_hours":12000,"media_errors":errors,"data_units_written":0,
                    "endurance_used_percent":10,"available_spare_percent":100,
                    "spare_threshold_percent":10,"critical_warning":0
                }}]
            }))
            .unwrap()
        };
        let now = NaiveDate::from_ymd_opt(2026, 1, 1).unwrap();
        let one = estimate(&hw, &sample(0), &[], None, now);
        let many = estimate(&hw, &sample(0), &[sample(0), sample(0)], None, now);
        assert_eq!(one.components.len(), 4);
        assert_eq!(one.any_failure_probability, many.any_failure_probability);
        assert!(many.alerts.is_empty());
        let changed = estimate(&hw, &sample(1), &[sample(0)], None, now);
        assert!(changed.alerts[0].contains("increased"));
    }
}
