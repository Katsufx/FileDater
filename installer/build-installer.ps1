$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
$exe = Join-Path $root "dist\filedater.exe"
if (-not (Test-Path $exe)) {
    throw "Binaire introuvable : $exe. Construisez-le d'abord avec 'cargo build --release', puis copiez-le dans dist\."
}

$icon = Join-Path $root "assets\filedater.ico"
if (-not (Test-Path $icon)) {
    throw "Icône introuvable : $icon. Régénérez-la avec 'tools\make-icon.ps1'."
}

$candidates = @(
    (Join-Path $env:ProgramFiles "Inno Setup 6\ISCC.exe"),
    (Join-Path ${env:ProgramFiles(x86)} "Inno Setup 6\ISCC.exe"),
    (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe")
)
$iscc = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $iscc) {
    $cmd = Get-Command ISCC.exe -ErrorAction SilentlyContinue
    if ($cmd) { $iscc = $cmd.Source }
}
if (-not $iscc) {
    throw "ISCC.exe introuvable. Installez Inno Setup 6 : winget install --id JRSoftware.InnoSetup -e"
}

$cargo = Get-Content (Join-Path $root "Cargo.toml") -Raw
if ($cargo -notmatch '(?m)^version\s*=\s*"([^"]+)"') {
    throw "Version introuvable dans Cargo.toml."
}
$version = $Matches[1]

# VersionInfoVersion exige quatre nombres : 0.3.0-beta -> 0.3.0.0.
$fileVersion = ($version -split '[-+]')[0]
$parts = @($fileVersion.Split('.'))
while ($parts.Count -lt 4) { $parts += "0" }
$fileVersion = ($parts[0..3] -join '.')

Write-Host "Compilation avec $iscc (version $version, fichier $fileVersion)"
& $iscc "/DAppVersion=$version" "/DAppFileVersion=$fileVersion" (Join-Path $PSScriptRoot "FileDater.iss")
if ($LASTEXITCODE -ne 0) {
    throw "La compilation de l'installateur a échoué (code $LASTEXITCODE)."
}

$out = Join-Path $root "dist\installer\FileDater-$version-setup.exe"
if (-not (Test-Path $out)) {
    throw "Installateur attendu introuvable : $out"
}
Get-Item $out | Select-Object FullName, Length, LastWriteTime
