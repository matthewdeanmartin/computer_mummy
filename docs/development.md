# Building Computer Mummy

Install the [Rust MSVC toolchain](https://rustup.rs/) and Visual Studio C++ build tools on Windows x64. CI uses Rust 1.89.0. From the repository root run the first command below to build. The other commands exercise the CLI. To enable the daily report, run `bash scripts/install-bashrc.sh` in Git Bash after building.

```powershell
cargo build --release --locked
.\target\release\computer_mummy.exe
.\target\release\computer_mummy.exe --refresh --full --no-color
.\target\release\computer_mummy.exe --full --since 2019-06-01
.\target\release\computer_mummy.exe --kind laptop --typical-years 7
.\target\release\computer_mummy.exe --space "$env:LOCALAPPDATA"
.\target\release\computer_mummy.exe --space C:\ --json
```

## Checks and publishing

Read [CONTRIBUTING.md](https://github.com/matthewdeanmartin/computer_mummy/blob/main/CONTRIBUTING.md) for the review checklist and [Windows releases](releases.md) for packaging. GNU Make is optional for the Rust build.

- Install [uv](https://docs.astral.sh/uv/) and use `make docs web-test` to build the MkDocs guide and stage the product site. Preview with `python -m http.server 8000 --bind 127.0.0.1 --directory target/pages`. The Pages workflow publishes only this output. The landing page uses local SVG and CSS, with no scripts or analytics.
- Read the Docs uses the same MkDocs configuration. [Import the public repository](https://docs.readthedocs.com/platform/stable/intro/import-guide.html) with the name `computer-mummy` and default branch `main`. Use the root `.readthedocs.yaml`. Verify the initial build and GitHub webhook. To change documentation dependencies edit `docs/requirements.in` and run the compile command at the top of `docs/requirements.txt`.
- Release tools and zizmor live in `tools/pyproject.toml`. After a deliberate update, run `uv lock --project tools` and review `tools/uv.lock`. The manager is pinned to a Git commit for its Cargo support.
- Workflow checks use Go, uv and GitHub CLI with `gh extension install github/gh-actions-lock --pin v0.5.1`. Pin exact action versions. `make actions-lock` records their commit IDs and transitive actions in `.github/workflows/actions.lock`. Run `make lint-actions actions-lock-verify` for actionlint, offline zizmor and lock verification. CI also runs the online zizmor audit.

## Viewing and rebuilding the math notes

Open `docs/math.pdf` directly or run `make view-math` to use the system PDF viewer. The PDF is included in the repository. Viewing it requires no TeX installation.

Edit [docs/math.md](math.md) for content and [scripts/math-template.tex](https://github.com/matthewdeanmartin/computer_mummy/blob/main/scripts/math-template.tex) for layout. Run `make math-pdf` to regenerate both `docs/math.tex` and `docs/math.pdf`. The build uses Python 3, Pandoc 3 and pdfLaTeX from a distribution such as TinyTeX or TeX Live. Put the tools on PATH. On Windows the script also recognizes portable copies under `target/doc-tools/pandoc-*/` and `target/doc-tools/TinyTeX/bin/windows/`. Cargo clean removes these local copies.

Without Make, run these commands from the repository root.

```sh
python scripts/math_docs.py build
python scripts/math_docs.py view
```

To compile the included LaTeX on its own, run `pdflatex math.tex` twice from the `docs` directory. The second pass resolves bookmarks and table widths.
