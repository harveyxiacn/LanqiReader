$ErrorActionPreference = "Stop"
Push-Location (Split-Path $PSScriptRoot -Parent)
$previous = $env:CARGO_ENCODED_RUSTFLAGS
try {
    $cargoHome = if ($env:CARGO_HOME) { $env:CARGO_HOME } else { Join-Path $env:USERPROFILE ".cargo" }
    $env:CARGO_ENCODED_RUSTFLAGS = @(
        "--remap-path-prefix=$cargoHome=/cargo",
        "--remap-path-prefix=$env:USERPROFILE=/user",
        "--remap-path-prefix=$PWD=/lanqi"
    ) -join [char]31
    cargo build --release --locked
    if ($LASTEXITCODE) { throw "Release build failed" }
    cargo test --release --locked
    if ($LASTEXITCODE) { throw "Release tests failed" }
    python scripts/package.py
    if ($LASTEXITCODE) { throw "Packaging failed" }
} finally {
    $env:CARGO_ENCODED_RUSTFLAGS = $previous
    Pop-Location
}
