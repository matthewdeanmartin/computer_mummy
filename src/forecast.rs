//! Conditional survival of the installed components. See README for the source
//! populations, the time-scale assumption and the shared Gamma prior.
use super::{Hardware, Sample};
use chrono::{Months, NaiveDate};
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
    as_of: String,
    through_dates: [String; 3],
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

fn fit(mut parts: Vec<Part>, age_basis: String, alerts: Vec<String>, today: NaiveDate) -> Forecast {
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
        as_of: today.to_string(),
        through_dates: HORIZONS.map(|years| (today + Months::new(12 * years as u32)).to_string()),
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
    manufactured: Option<&str>,
    since: Option<NaiveDate>,
    today: NaiveDate,
) -> (f64, String) {
    if let Some(date) = since {
        return (
            years(date, today),
            format!("In service since {date} (--since)"),
        );
    }
    if let Some(built) = manufactured.and_then(|s| service_date(s, today).ok()) {
        return (
            years(built, today),
            format!("Built {built} (Lenovo factory record)"),
        );
    }
    let bios = bios
        .and_then(|s| s.parse::<NaiveDate>().ok())
        .filter(|d| *d <= today);
    if let Some((launch, source)) = cpu.and_then(super::vintage::lookup)
        && launch <= today
    {
        return (years(launch, today), source);
    }
    match bios {
        Some(date) => (
            years(date, today),
            format!("Age proxy from BIOS release ({date})"),
        ),
        None => (0., "No build date found, using first-year rates".into()),
    }
}

pub fn estimate(
    hw: &Hardware,
    current: &Sample,
    history: &[Sample],
    since: Option<NaiveDate>,
    today: NaiveDate,
) -> Forecast {
    let (age, basis) = platform_age(
        hw.cpu.as_deref(),
        hw.bios_release.as_deref(),
        hw.lenovo_mfg_date.as_deref(),
        since,
        today,
    );
    let mut parts = vec![Part::new("Board", age, BOARD), Part::new("CPU", age, CPU)];
    let mut alerts = vec![];
    let modules = hw.memory_modules.as_deref().unwrap_or_default();
    if modules.is_empty() {
        parts.push(Part::new("RAM", age, RAM));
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
    fit(parts, basis, alerts, today)
}

impl Forecast {
    pub fn print_age(&self) {
        println!(
            "{} · Age used for forecast: {:.1} years",
            self.age_basis, self.components[0].age_years
        );
    }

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
            if self.components.iter().any(|p| p.name == "RAM") {
                println!("No RAM inventory. Assuming one module.");
            }
            println!(
                "Surviving to today lowers the model's expected failure rate by {:.0}% at this age.",
                100. * (1. - self.posterior_mean_frailty)
            );
        }
        let [one, three, five] = self.any_failure_probability.map(|v| 100. * v);
        let coverage = if self.components.iter().any(|p| p.name.starts_with("SSD ")) {
            "board, CPU, RAM or SSD"
        } else {
            "board, CPU or RAM"
        };
        println!("Chance of at least one failure* ({coverage})");
        println!(
            "  {one:.1}% within the next year · {three:.1}% within 3 years · {five:.1}% within 5 years"
        );
        if full {
            let [y1, y3, y5] = &self.through_dates;
            println!(
                "All three periods start {} and end {y1}, {y3} and {y5}.",
                self.as_of
            );
        }
        println!(
            "Median time to first failure* · ~{:.1} years from today",
            self.median_years_to_first_failure
        );
        println!("{}", self.note);
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn today() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 26).unwrap()
    }

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-10, "{a} != {b}");
    }

    #[test]
    fn recovers_both_squaretrade_calibration_points() {
        let input = Baseline {
            assumed_first_year_probability: 0.047,
            ..BOARD
        };
        let report = fit(
            vec![Part::new("Laptop", 0., input)],
            String::new(),
            vec![],
            today(),
        );
        close(report.any_failure_probability[0], 0.047);
        close(report.any_failure_probability[1], 0.204);
        close(report.posterior_mean_frailty, 1.);
    }

    #[test]
    fn conditional_risk_is_one_minus_survival_ratio() {
        let shape = aging_shape();
        let age = 8.;
        let cohort_survival = |t: f64| 1. / (1. + odds(0.01) * t.powf(shape));
        let report = fit(
            vec![Part::new("Board", age, BOARD)],
            String::new(),
            vec![],
            today(),
        );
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
                today(),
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
    fn different_platforms_and_module_counts_change_the_forecast() {
        let sample: Sample = serde_json::from_value(serde_json::json!({
            "generated_at":0,"ram_used_bytes":0,"ram_total_bytes":0,"volumes":[]
        }))
        .unwrap();
        let mut hw:Hardware=serde_json::from_value(serde_json::json!({
            "generated_at":0,"wear":[],"cpu":"AMD Ryzen 7 7700X 8-Core Processor",
            "memory_modules":[{"manufacturer":"Example","part_number":"A","capacity_bytes":8589934592u64}]
        })).unwrap();
        let run = |hw: &Hardware| estimate(hw, &sample, &[], None, today());
        let amd = run(&hw);
        assert!(amd.age_basis.contains("2022"));
        hw.windows_installed = Some("2025-02-01".into());
        hw.bios_release = Some("2026-09-01".into());
        assert_eq!(
            run(&hw).any_failure_probability,
            amd.any_failure_probability
        );
        hw.memory_modules
            .as_mut()
            .unwrap()
            .push(crate::MemoryModule {
                manufacturer: "Example".into(),
                part_number: "B".into(),
                capacity_bytes: 8589934592,
            });
        let two = run(&hw);
        assert!(two.any_failure_probability[0] > amd.any_failure_probability[0]);
        hw.cpu = Some("Intel(R) Core(TM) i7-6700 CPU".into());
        let intel = run(&hw);
        assert!(intel.age_basis.contains("2015"));
        assert_ne!(intel.any_failure_probability, two.any_failure_probability);
        hw.cpu = Some("Unrecognized CPU".into());
        assert!(run(&hw).age_basis.contains("BIOS"));
    }

    #[test]
    fn service_date_overrides_proxies_and_rejects_future_values() {
        let now = NaiveDate::from_ymd_opt(2026, 12, 26).unwrap();
        let cpu = Some("Intel(R) Core(TM) i7-8750H CPU @ 2.20GHz");
        let bios = Some("2020-11-12");
        let age = platform_age(cpu, bios, None, None, now).0;
        assert!((8.5..8.7).contains(&age));
        assert!(service_date("2026-12-27", now).is_err());
        assert!(service_date("2025-02-29", now).is_err());
        let since = service_date("2024-12-26", now).unwrap();
        close(
            platform_age(cpu, bios, Some("2019-04-23"), Some(since), now).0,
            730. / 365.2425,
        );
        close(platform_age(None, None, None, None, now).0, 0.);
    }

    #[test]
    fn factory_age_ignores_firmware_updates_and_risk_changes_with_time() {
        let forecast = |now, bios| {
            let (age, basis) = platform_age(
                Some("Intel Core i7-8750H"),
                Some(bios),
                Some("2019-04-23"),
                None,
                now,
            );
            fit(vec![Part::new("Board", age, BOARD)], basis, vec![], now)
        };
        let original = forecast(today(), "2020-11-12");
        let updated = forecast(today(), "2026-09-01");
        assert_eq!(
            original.any_failure_probability,
            updated.any_failure_probability
        );
        close(
            original.components[0].age_years,
            years("2019-04-23".parse().unwrap(), today()),
        );
        assert_eq!(
            original.through_dates,
            ["2027-12-26", "2029-12-26", "2031-12-26"]
        );
        let earlier = forecast("2024-02-29".parse().unwrap(), "2020-11-12");
        assert_ne!(
            original.any_failure_probability,
            earlier.any_failure_probability
        );
        assert_eq!(earlier.through_dates[0], "2025-02-28");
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
