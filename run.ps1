$ErrorActionPreference = "Stop"

$winlibs = Get-ChildItem "$env:LOCALAPPDATA\Microsoft\WinGet\Packages" -Directory -Filter "BrechtSanders.WinLibs*" -ErrorAction SilentlyContinue |
    Select-Object -First 1
$mingw = if ($winlibs) { Join-Path $winlibs.FullName "mingw64\bin" } else { "" }
$env:Path = "$env:USERPROFILE\.cargo\bin;$mingw;$env:Path"
$env:RUSTUP_TOOLCHAIN = "stable-x86_64-pc-windows-gnu"
$env:CARGO_TARGET_DIR = "$env:LOCALAPPDATA\Temp\opencode\filedater-indigo-target"

Set-Location -Path $PSScriptRoot
cargo run --release @args
