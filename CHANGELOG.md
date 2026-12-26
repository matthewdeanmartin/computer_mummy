# Changelog

Changes follow [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Changed

- Git Bash shows Dashboard once per local day. Later sessions reuse a single line of up to 120 characters. Set `COMPUTER_MUMMY_SHOW_SUMMARY=0` before the startup hook to silence that line.

### Added

- Use `--one-line` for a fresh summary on demand.

## [0.2.0] - 2026-12-26
### Added
- Compare five colored terminal summaries with `--demo` and select one for live readings with `--layout`.
- Check the installed version with `--version`.

### Changed
- Dashboard is now the default. It highlights replacement timing, free space, drive health and RAM. Use `--compact` for the original short report.
- Git Bash reuses one daily Dashboard reading across color and plain-text sessions. After extracting the new ZIP, rerun `bash scripts/install-bashrc.sh` in Git Bash to upgrade.

## [0.1.0] - 2026-12-26
### Added
- Plan for replacement based on computer type, estimated age and continued use.
- Check disk space, supported NVMe health and estimated hardware failure risks on Windows.
- Scan a directory for large files or read a cached daily summary in Git Bash.
- Download the portable Windows x64 build and read the model notes as a PDF.
