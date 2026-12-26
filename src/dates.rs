use chrono::NaiveDate;
#[cfg(windows)]
use chrono::{TimeZone, Utc};
#[cfg(windows)]
pub fn read_bios_date() -> Option<NaiveDate> {
    use winreg::RegKey;
    use winreg::enums::HKEY_LOCAL_MACHINE;

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let bios = hklm
        .open_subkey("HARDWARE\\DESCRIPTION\\System\\BIOS")
        .ok()?;
    let raw: String = bios.get_value("BIOSReleaseDate").ok()?;
    parse_date(&raw)
}

#[cfg(not(windows))]
pub fn read_bios_date() -> Option<NaiveDate> {
    None
}

#[cfg(windows)]
pub fn read_install_date() -> Option<NaiveDate> {
    use winreg::RegKey;
    use winreg::enums::HKEY_LOCAL_MACHINE;

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let current = hklm
        .open_subkey("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion")
        .ok()?;
    let seconds: u32 = current.get_value("InstallDate").ok()?;
    Utc.timestamp_opt(seconds as i64, 0)
        .single()
        .map(|stamp| stamp.date_naive())
}

#[cfg(not(windows))]
pub fn read_install_date() -> Option<NaiveDate> {
    None
}

#[cfg(any(windows, test))]
fn parse_date(raw: &str) -> Option<NaiveDate> {
    let trimmed = raw.trim();
    let candidates = [
        "%m/%d/%Y", "%Y-%m-%d", "%Y/%m/%d", "%m/%d/%y", "%Y%m%d", "%m%d%Y",
    ];

    for candidate in candidates {
        if let Ok(date) = NaiveDate::parse_from_str(trimmed, candidate) {
            return Some(date);
        }
    }

    if let Some(head) = trimmed.split_whitespace().next() {
        for candidate in ["%m/%d/%Y", "%Y-%m-%d", "%Y/%m/%d"] {
            if let Ok(date) = NaiveDate::parse_from_str(head, candidate) {
                return Some(date);
            }
        }
    }

    None
}

#[test]
fn parses_common_dates() {
    assert_eq!(
        parse_date("05/24/2020"),
        NaiveDate::from_ymd_opt(2020, 5, 24)
    );
    assert_eq!(
        parse_date("2021-07-19"),
        NaiveDate::from_ymd_opt(2021, 7, 19)
    );
    assert_eq!(parse_date("n/a"), None);
}
