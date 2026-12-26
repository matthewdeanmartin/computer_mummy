//! CPU launch dates are only fallback evidence. See README for sources.
//! Match processor numbers, never a clock speed or a trailing core count.
use chrono::NaiveDate;

pub fn lookup(cpu: &str) -> Option<(NaiveDate, String)> {
    let cpu = cpu
        .to_ascii_lowercase()
        .replace("(tm)", "")
        .replace("(r)", "");
    let words: Vec<_> = cpu.split_whitespace().collect();
    if words.contains(&"intel") {
        if words
            .iter()
            .any(|word| matches!(*word, "i7-8750h" | "i5-8300h"))
        {
            return Some((
                NaiveDate::from_ymd_opt(2018, 5, 16)?,
                "CPU model launched Q2 2018 (age proxy)".into(),
            ));
        }
        for word in &words {
            if let Some(("i3" | "i5" | "i7" | "i9", model)) = word.split_once('-') {
                let digits = number(model)?;
                let generation = match digits.len() {
                    5 => &digits[..2],
                    4 if model[4..].starts_with('g') && digits.starts_with("1") => &digits[..2],
                    4 => &digits[..1],
                    _ => return None,
                }
                .parse::<usize>()
                .ok()?;
                let years = [
                    2011, 2012, 2013, 2015, 2015, 2016, 2017, 2018, 2019, 2020, 2021, 2022, 2023,
                ];
                let year = *years.get(generation.checked_sub(2)?)?;
                return family(year, format!("Intel Core gen {generation}"));
            }
        }
        if let Some(pos) = words.iter().position(|w| *w == "ultra") {
            let digits = number(words.get(pos + 2)?)?;
            if digits.len() != 3 {
                return None;
            }
            let series = &digits[..1];
            let year = match series {
                "1" => 2023,
                "2" => 2024,
                "3" => 2026,
                _ => return None,
            };
            return family(year, format!("Core Ultra series {series}"));
        }
    }
    if let Some(pos) = words.iter().position(|w| *w == "ryzen") {
        if !matches!(*words.get(pos + 1)?, "3" | "5" | "7" | "9") {
            return None;
        }
        let model = words[pos + 2..].iter().find(|w| **w != "pro")?;
        let digits = number(model)?;
        if digits.len() != 4 {
            return None;
        }
        let mobile = model[4..].starts_with(['u', 'h']);
        let series = &digits[..1];
        let year = match series {
            "1" => 2017,
            "2" => 2018,
            "3" => 2019,
            "4" => 2020,
            "5" if mobile || model[4..].starts_with('g') => 2021,
            "5" => 2020,
            "6" => 2022,
            "7" if mobile => 2023,
            "7" => 2022,
            "8" | "9" => 2024,
            _ => return None,
        };
        return family(year, format!("Ryzen {series}000"));
    }
    None
}

fn number(model: &str) -> Option<&str> {
    if !model.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return None;
    }
    Some(&model[..model.bytes().take_while(u8::is_ascii_digit).count()])
}

fn family(year: i32, name: String) -> Option<(NaiveDate, String)> {
    Some((
        NaiveDate::from_ymd_opt(year, 7, 1)?,
        format!("{name} family circa {year} (age proxy)"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Datelike;

    #[test]
    fn recognizes_generations_from_brand_strings() {
        for (brand, year) in [
            ("Intel(R) Core(TM) i5-6500 CPU @ 3.20GHz", 2015),
            ("11th Gen Intel(R) Core(TM) i7-1165G7 @ 2.80GHz", 2020),
            ("13th Gen Intel(R) Core(TM) i9-13900K", 2022),
            ("Intel(R) Core(TM) Ultra 7 155H", 2023),
            ("AMD Ryzen 7 PRO 7840U w/ Radeon 780M Graphics", 2023),
            ("AMD Ryzen 9 5950X 16-Core Processor", 2020),
            ("AMD Ryzen 5 5600H with Radeon Graphics", 2021),
        ] {
            assert_eq!(lookup(brand).unwrap().0.year(), year, "{brand}");
        }
    }

    #[test]
    fn rejects_unknown_formats() {
        for brand in [
            "Intel Xeon CPU 5800",
            "AMD Ryzen Threadripper 3990X",
            "Ryzen 7",
            "Ryzen AI 9 HX 370",
            "Intel i9-99999",
            "",
        ] {
            assert!(lookup(brand).is_none(), "{brand}");
        }
    }
}
