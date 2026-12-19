$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
try {
    cargo build --release --locked
    if ($LASTEXITCODE -ne 0) { throw 'Build failed' }
    $metadata = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
    $exe = Join-Path $metadata.target_directory 'release/vay-engine.exe'
    New-Item -ItemType Directory -Force -Path dist | Out-Null
    Compress-Archive -Path $exe -DestinationPath dist/DropLab-Windows.zip -Force
} finally {
    Pop-Location
}
