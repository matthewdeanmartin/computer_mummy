use std::{fs, process::Command};

fn cli() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_computer_mummy"));
    cmd.env_remove("NO_COLOR");
    cmd
}

#[test]
fn demo_is_a_read_only_gallery_of_five_terminal_sized_reports() {
    let dir = std::env::temp_dir().join(format!("computer-mummy-demo-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let out = cli()
        .args(["--demo", "--no-color"])
        .env("LOCALAPPDATA", &dir)
        .env("XDG_CACHE_HOME", &dir)
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(!dir.join("computer_mummy/state.json").exists());
    fs::remove_dir(&dir).unwrap();
    let all = String::from_utf8(out.stdout).unwrap();
    assert!(!all.contains('\x1b'));
    let names = ["dashboard", "ledger", "timeline", "watchlist", "memento"];
    let mut reports = Vec::new();
    for (i, name) in names.into_iter().enumerate() {
        let out = cli()
            .args(["--demo", name])
            .env("NO_COLOR", "1")
            .output()
            .unwrap();
        assert!(out.status.success());
        let text = String::from_utf8(out.stdout).unwrap();
        assert_eq!(
            cli()
                .args(["--demo", "--layout", &(i + 1).to_string(), "--no-color"])
                .output()
                .unwrap()
                .stdout,
            text.as_bytes()
        );
        assert!((15..=20).contains(&text.lines().count()), "{text}");
        assert!(text.lines().all(|s| s.chars().count() < 80), "{text}");
        for expected in [
            "SAMPLE DATA",
            &name.to_uppercase(),
            "Dec 2028",
            "LOW",
            "-12.0",
            "page file +4.0",
            "NVMe",
            "RAM",
        ] {
            assert!(text.contains(expected), "{name} missing {expected}");
        }
        reports.push(text);
    }
    assert_eq!(all, reports.join("\n"));
}

#[test]
fn colors_are_optional_and_low_space_has_a_text_label() {
    let out = cli().args(["--demo", "4"]).output().unwrap();
    assert!(out.status.success());
    let report = String::from_utf8(out.stdout).unwrap();
    assert!(report.contains("\x1b[1;31mLOW\x1b[0m"));
    assert!(report.contains("--space C:"));
}

#[test]
fn version_matches_the_cargo_package() {
    let out = cli().arg("--version").output().unwrap();
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap().trim(),
        concat!("Computer Mummy ", env!("CARGO_PKG_VERSION"))
    );
}

#[test]
fn incompatible_or_unknown_options_fail_before_collecting_data() {
    for args in [
        ["--compact", "--demo"],
        ["--compact", "--full"],
        ["--compact", "--json"],
        ["--one-line", "--compact"],
        ["--one-line", "--demo"],
        ["--one-line", "--json"],
        ["--startup", "--one-line"],
        ["--demo", "6"],
        ["--demo", "--refresh"],
        ["--demo", "--full"],
        ["--demo", "--json"],
        ["--layout", "invalid"],
        ["--layout", ""],
    ] {
        let out = cli().args(args).output().unwrap();
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
    }
}
