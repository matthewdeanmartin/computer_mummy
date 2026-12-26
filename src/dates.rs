use chrono::NaiveDate;
#[cfg(windows)]
use chrono::{TimeZone, Utc};

#[cfg(windows)]
pub fn lenovo_mfg_date() -> Option<String> {
    use winreg::{
        RegKey,
        enums::{HKEY_LOCAL_MACHINE, KEY_READ, KEY_WOW64_32KEY, KEY_WOW64_64KEY},
    };
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let bios = hklm.open_subkey(r"HARDWARE\DESCRIPTION\System\BIOS").ok()?;
    let maker: String = bios.get_value("SystemManufacturer").ok()?;
    if !maker.trim().eq_ignore_ascii_case("lenovo") {
        return None;
    }
    let product: String = bios.get_value("SystemProductName").ok()?;
    [KEY_WOW64_32KEY, KEY_WOW64_64KEY]
        .into_iter()
        .find_map(|view| {
            let info = hklm
                .open_subkey_with_flags(r"SOFTWARE\Lenovo\MachineInfo", KEY_READ | view)
                .ok()?;
            let model: String = info.get_value("MTM").ok()?;
            let raw: String = info.get_value("MFGDATE").ok()?;
            factory_date(&product, &model, &raw, chrono::Local::now().date_naive())
                .map(|d| d.to_string())
        })
}

#[cfg(not(windows))]
pub fn lenovo_mfg_date() -> Option<String> {
    None
}

#[cfg(any(windows, test))]
fn factory_date(product: &str, model: &str, raw: &str, today: NaiveDate) -> Option<NaiveDate> {
    if model.trim().is_empty() || !model.trim().eq_ignore_ascii_case(product.trim()) {
        return None;
    }
    let date = NaiveDate::parse_from_str(raw.trim(), "%m-%d-%Y").ok()?;
    (date <= today && date >= NaiveDate::from_ymd_opt(1981, 1, 1)?).then_some(date)
}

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
fn factory_date_requires_matching_model_and_plausible_date() {
    let today = NaiveDate::from_ymd_opt(2026, 12, 26).unwrap();
    assert_eq!(
        factory_date("A", "a ", "04-23-2019", today),
        NaiveDate::from_ymd_opt(2019, 4, 23)
    );
    for (model, raw) in [
        ("B", "04-23-2019"),
        ("A", "02-29-2019"),
        ("A", "01-01-2099"),
        ("A", "01-01-1900"),
    ] {
        assert_eq!(factory_date("A", model, raw, today), None);
    }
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
