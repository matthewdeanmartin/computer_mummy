# Windows releases

The release asset is a portable Windows x64 ZIP with a SHA-256 file. It contains `computer_mummy.exe`, a README and two Git Bash scripts. The executable is unsigned. The checksum detects changes to the archive.

## Prepare a release

1. Merge the changes and their `[Unreleased]` entries into `main`. Run [Prepare Release](https://github.com/matthewdeanmartin/computer_mummy/actions/workflows/prepare-release.yml) on `main`. Choose a stable version such as `0.2.0` or use `auto` for the manager's next or pending version.
2. The [keepachangelog-manager fork](https://github.com/matthewdeanmartin/keepachangelog-manager/blob/0cba78de37760bed4524eebddf67b1093ed08e9c/docs/non-python.md) updates the changelog, Cargo package version and matching local lock entry. It pushes a release branch with a recovery manifest under `.kaclm/releases`. Review the changed files. Keep the manifest in Git.
3. After Windows tests and version checks pass, use the workflow summary link to open a PR. Merge it to `main`. If a release is already prepared on main, run [Create Draft Release](https://github.com/matthewdeanmartin/computer_mummy/actions/workflows/draft-release.yml) directly.
4. A change to a release manifest on main triggers the draft workflow. It rebuilds the merged commit, tests the ZIP, checks its version and attaches it and its checksum to a draft for that commit.
5. Review the notes, commit and both files under [Releases](https://github.com/matthewdeanmartin/computer_mummy/releases). Publish manually to create the `vX.Y.Z` tag. No registry upload is involved.

For a transient failure, rerun the failed jobs. Before publication, a manual draft run on main can refresh the assets for the same pending version. After publication use a new patch version for corrections.

## Test the package locally

In PowerShell with Rust and Git for Windows installed, start from the repository root.

```powershell
cargo test --locked
cargo build --release --locked
.\scripts\package.ps1
& 'C:\Program Files\Git\bin\bash.exe' scripts/test-package.sh
```

The package test expects one ZIP under `dist`. It checks the digest, starts the executable with `--help` and tests installation and daily caching in a temporary home. On a prepared release branch, check the actual version with `uv run --project tools --locked kaclm release-verify --version 0.1.0`, substituting the prepared version.
