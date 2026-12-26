//! Replacement planning uses active service life, independently of repair risk.
//! Sources and assumptions for both distributions are in the README.
use chrono::{Months, NaiveDate};
use serde::Serialize;
use std::{f64::consts::LN_2, io};

#[derive(Clone, Copy, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Laptop,
    Desktop,
}

impl Kind {
    pub fn parse(value: &str) -> io::Result<Self> {
        match value {
            "laptop" => Ok(Self::Laptop),
            "desktop" => Ok(Self::Desktop),
            _ => Err(io::Error::other("--kind expects laptop or desktop")),
        }
    }

    // The first parameter approximates median active use (JRC, pp. 21–22).
    // Only the shape comes from the EPA review, table 6, residential curves.
    fn parameters(self) -> (f64, f64) {
        match self {
            Self::Laptop => (5., 1.7),
            Self::Desktop => (6., 2.1),
        }
    }
}

#[cfg(windows)]
pub fn detect() -> Option<Kind> {
    use windows_sys::Win32::System::Power::{
        POWER_PLATFORM_ROLE_V2, PlatformRoleDesktop, PlatformRoleMobile, PlatformRoleWorkstation,
        PowerDeterminePlatformRoleEx,
    };
    // SAFETY: synchronous query with a supported version and no pointers.
    let role = unsafe { PowerDeterminePlatformRoleEx(POWER_PLATFORM_ROLE_V2) };
    if role == PlatformRoleMobile {
        Some(Kind::Laptop)
    } else if role == PlatformRoleDesktop || role == PlatformRoleWorkstation {
        Some(Kind::Desktop)
    } else {
        None
    }
}

#[cfg(not(windows))]
pub fn detect() -> Option<Kind> {
    None
}

#[derive(Serialize)]
pub struct Plan {
    kind: Kind,
    kind_source: &'static str,
    typical_years: f64,
    custom_typical_years: bool,
    shape: f64,
    age_years: f64,
    median_years_remaining: f64,
    median_total_years: f64,
    median_month: String,
    p25_years_remaining: f64,
    p75_years_remaining: f64,
    p25_month: String,
    p75_month: String,
    confidence: &'static str,
}

pub fn typical(value: &str) -> io::Result<f64> {
    value
        .parse::<f64>()
        .ok()
        .filter(|n| (1.0..=50.).contains(n))
        .ok_or_else(|| {
            io::Error::other("--typical-years expects a total service life from 1 to 50 years")
        })
}

// S(t) = exp(-ln(2) (t / median)^shape). Solve S(age + t) / S(age) = 1 - p.
// The conditional time is positive even after the population median has passed.
fn remaining(age: f64, median: f64, shape: f64, p: f64) -> f64 {
    median * ((age / median).powf(shape) - (-p).ln_1p() / LN_2).powf(1. / shape) - age
}

fn month(today: NaiveDate, years: f64) -> String {
    (today + Months::new((12. * years).round() as u32))
        .format("%Y-%m")
        .to_string()
}

fn display_month(iso: &str) -> String {
    NaiveDate::parse_from_str(&format!("{iso}-01"), "%Y-%m-%d")
        .unwrap()
        .format("%b %Y")
        .to_string()
}

fn duration(years: f64) -> String {
    let months = (years * 12.).round() as u32;
    match (months / 12, months % 12) {
        (0, 0) => "under a month".into(),
        (0, 1) => "1 month".into(),
        (0, m) => format!("{m} months"),
        (1, 0) => "1 year".into(),
        (y, 0) => format!("{y} years"),
        _ => format!("{years:.1} years"),
    }
}

impl Plan {
    pub(crate) fn summary(&self) -> (String, String, String, String) {
        (
            display_month(&self.p25_month),
            display_month(&self.median_month),
            display_month(&self.p75_month),
            duration(self.median_years_remaining),
        )
    }
    pub fn new(today: NaiveDate, age: f64, kind: Option<Kind>, typical: Option<f64>) -> Self {
        let (kind, source) = if let Some(kind) = kind {
            (kind, "--kind")
        } else if let Some(kind) = detect() {
            (kind, "Windows platform role")
        } else {
            (Kind::Laptop, "assumed, use --kind to change")
        };
        let (default, shape) = kind.parameters();
        let median = typical.unwrap_or(default);
        let [low, mid, high] = [0.25, 0.5, 0.75].map(|p| remaining(age, median, shape, p));
        Self {
            kind,
            kind_source: source,
            typical_years: median,
            custom_typical_years: typical.is_some(),
            shape,
            age_years: age,
            median_years_remaining: mid,
            median_total_years: age + mid,
            median_month: month(today, mid),
            p25_years_remaining: low,
            p75_years_remaining: high,
            p25_month: month(today, low),
            p75_month: month(today, high),
            confidence: "low",
        }
    }
    pub fn print(&self, full: bool) {
        println!(
            "Plan for replacement around {}* · Median time left: {}",
            display_month(&self.median_month),
            duration(self.median_years_remaining),
        );
        println!(
            "Middle 50% of replacement dates: {} to {}",
            display_month(&self.p25_month),
            display_month(&self.p75_month)
        );
        if full {
            let source = if self.custom_typical_years {
                "--typical-years"
            } else {
                "JRC estimate"
            };
            println!(
                "{:?} ({}) · Typical service life from new: {} ({source})",
                self.kind,
                self.kind_source,
                duration(self.typical_years)
            );
            println!(
                "Median total service life at this age: {:.1} years",
                self.median_total_years
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn plan(kind: Kind, age: f64) -> Plan {
        Plan::new(
            NaiveDate::from_ymd_opt(2026, 12, 26).unwrap(),
            age,
            Some(kind),
            None,
        )
    }

    #[test]
    fn new_machine_reproduces_population_median() {
        assert_eq!(plan(Kind::Laptop, 0.).median_years_remaining, 5.);
        assert_eq!(plan(Kind::Desktop, 0.).median_years_remaining, 6.);
    }

    #[test]
    fn quantiles_match_conditional_survival_and_decline_with_age() {
        for kind in [Kind::Laptop, Kind::Desktop] {
            let (median, k) = kind.parameters();
            let log_survival = |t: f64| -LN_2 * (t / median).powf(k);
            let mut last = f64::INFINITY;
            for age in [0., 2., 5., 7.75, 12., 20.] {
                let r = plan(kind, age);
                let mut lower = 0.;
                for (t, p) in [
                    (r.p25_years_remaining, 0.25),
                    (r.median_years_remaining, 0.5),
                    (r.p75_years_remaining, 0.75),
                ] {
                    assert!(t > lower);
                    assert!(
                        ((log_survival(age + t) - log_survival(age)).exp() - (1. - p)).abs()
                            < 1e-10
                    );
                    lower = t;
                }
                assert!(r.median_years_remaining < last);
                last = r.median_years_remaining;
            }
        }
    }

    #[test]
    fn calendar_rollover_and_custom_cycle() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
        let r = Plan::new(today, 7.75, Some(Kind::Laptop), None);
        assert_eq!(r.median_month, "2028-12");
        assert_eq!(r.p25_month, "2027-10");
        assert_eq!(r.p75_month, "2030-09");
        let custom = Plan::new(today, 7.75, Some(Kind::Laptop), Some(7.));
        assert!(custom.median_years_remaining > r.median_years_remaining);
        assert_eq!(duration(r.median_years_remaining), "2 years");
        assert!(typical("NaN").is_err());
        assert!(typical("-1").is_err());
        assert!(Kind::parse("server").is_err());
    }
}
