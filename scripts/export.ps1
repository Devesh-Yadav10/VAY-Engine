param([switch]$DebugBuild)
$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
try {
    $profile = if ($DebugBuild) { 'debug' } else { 'release' }
    if ($DebugBuild) { cargo build --locked } else { cargo build --release --locked }
    if ($LASTEXITCODE -ne 0) { throw 'Build failed' }
    $metadata = cargo metadata --no-deps --format-version 1 | ConvertFrom-Json
    $exe = Join-Path $metadata.target_directory "$profile/vay-engine.exe"
    New-Item -ItemType Directory -Force -Path dist | Out-Null
    $zip = if ($DebugBuild) { 'dist/VAY-Engine-Debug.zip' } else { 'dist/VAY-Engine-Windows.zip' }
    Compress-Archive -Path $exe, 'LICENSE', 'BRANDING.md', 'THIRD_PARTY.txt' -DestinationPath $zip -Force
    $archive = [System.IO.Compression.ZipFile]::OpenRead((Resolve-Path $zip).Path)
    try {
        $entry = $archive.GetEntry('vay-engine.exe')
        if (!$entry -or $entry.Length -ne (Get-Item $exe).Length) { throw 'Archive verification failed' }
    } finally {
        $archive.Dispose()
    }
} finally {
    Pop-Location
}
