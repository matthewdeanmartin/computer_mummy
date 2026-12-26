# Contributing to Computer Mummy

Windows x64 with the MSVC Rust toolchain is the supported target. Start with [the build guide](docs/development.md). The startup hook and the packaging tests use Git Bash.

1. Create a branch from `main`. Keep the default report fast and offline. Leave slow probes and directory scans behind explicit options.
2. Add a test for the changed behavior. Use synthetic dates, inventories and paths. Keep real machine identifiers and hardware history out of commits and test fixtures.
3. Run `make check` and `cargo clippy --locked --all-targets -- -D warnings`. For installer changes, run the [Windows package checks](docs/releases.md#test-the-package-locally).
4. Describe the user-visible change under `[Unreleased]` in [CHANGELOG.md](CHANGELOG.md). Run `make changelog-check`. Leave version bumps to [the release process](docs/releases.md).
5. Open a pull request describing what changed, what you tested and any Windows or device limitations.

For model changes, cite the data source, distinguish measurements from assumptions and update the worked example in [docs/math.md](docs/math.md). Run `make math-pdf` and commit the generated LaTeX and PDF with the Markdown.

For documentation and product page changes, run `make docs web-test`. For workflow changes, run `make actions-lock`, review the resolved commits and run `make lint-actions actions-lock-verify`. Include the updated lockfile in your pull request.
