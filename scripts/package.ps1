# Run from the repository root after cargo build --release --locked.
$ErrorActionPreference = 'Stop'
$metadata = cargo metadata --no-deps --format-version 1 --locked | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { throw 'Cargo metadata failed' }
$version = ($metadata.packages | Where-Object name -eq 'computer_mummy').version
if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Expected a stable release version' }
if ((rustc -vV) -notcontains 'host: x86_64-pc-windows-msvc') { throw 'Use Windows x64 MSVC' }

# Stage only the portable executable, user instructions and Git Bash integration.
$stage = New-Item -ItemType Directory -Path "target/package-$([guid]::NewGuid())"
New-Item -ItemType Directory -Path "$stage/scripts" | Out-Null
Copy-Item 'target/release/computer_mummy.exe' -Destination $stage
# The ZIP does not include the repository's docs tree.
$source = "https://github.com/matthewdeanmartin/computer_mummy/blob/v$version/"
$readme = Get-Content README.md -Raw -Encoding utf8
$readme.Replace('](docs/', "](" + $source + 'docs/').Replace('](CONTRIBUTING.md)', "](" + $source + 'CONTRIBUTING.md)') |
    Set-Content "$stage/README.md" -Encoding utf8
Copy-Item 'scripts/install-bashrc.sh','scripts/startup.bash' -Destination "$stage/scripts"
& "$stage/computer_mummy.exe" --help
if ($LASTEXITCODE -ne 0) { throw 'The packaged executable failed to start' }

New-Item -ItemType Directory -Force -Path dist | Out-Null
$name = "computer_mummy-$version-windows-x86_64.zip"
Compress-Archive -Path "$stage/*" -DestinationPath "dist/$name" -Force
$hash = (Get-FileHash "dist/$name" -Algorithm SHA256).Hash.ToLowerInvariant()
"$hash  $name`n" | Set-Content "dist/$name.sha256" -Encoding ascii -NoNewline
