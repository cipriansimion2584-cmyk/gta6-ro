param(
    [string]$Version = "v1.33",
    [string]$PrebuiltDll = "",
    [string]$SignCertThumbprint = "",
    [string]$TimestampUrl = ""
)

$ErrorActionPreference = "Stop"
$RepoRoot = Split-Path -Parent $PSScriptRoot
$DistDir = Join-Path $RepoRoot "dist"
$StageDir = Join-Path $DistDir "stage_$Version"
$ZipPath = Join-Path $DistDir "GTA6-RO-$Version.zip"
$SetupOutPath = Join-Path $DistDir "GTA6-RO-Setup.exe"

New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

# Ensure MSVC linker is available if run from a bare shell
$needVcvars = -not (Get-Command "link.exe" -ErrorAction SilentlyContinue)
$vcvars = "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat"

function Invoke-Cargo {
    param([string]$CargoCmd)
    if ($needVcvars -and (Test-Path -LiteralPath $vcvars)) {
        cmd /c "call `"$vcvars`" >nul && $CargoCmd"
    } else {
        cmd /c $CargoCmd
    }
    if ($LASTEXITCODE -ne 0) {
        throw "Cargo command failed: $CargoCmd"
    }
}

function Invoke-AuthenticodeSign {
    param([string]$FilePath)
    if (-not $SignCertThumbprint) { return }
    $signtool = Get-Command "signtool.exe" -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source -First 1
    if (-not $signtool) {
        $signtool = Get-ChildItem "C:\Program Files (x86)\Windows Kits\10\bin\*\x64\signtool.exe" -ErrorAction SilentlyContinue |
            Sort-Object FullName -Descending | Select-Object -ExpandProperty FullName -First 1
    }
    if (-not $signtool) {
        throw "signtool.exe nu a fost gasit pentru semnarea Authenticode."
    }
    $signArgs = @("sign", "/fd", "SHA256", "/sha1", $SignCertThumbprint)
    if ($TimestampUrl) {
        $signArgs += @("/tr", $TimestampUrl, "/td", "SHA256")
    }
    $signArgs += $FilePath
    & $signtool @signArgs
    if ($LASTEXITCODE -ne 0) { throw "signtool sign a esuat pentru $FilePath" }
    & $signtool verify /pa /v $FilePath
    if ($LASTEXITCODE -ne 0) { throw "signtool verify a esuat pentru $FilePath" }
}

Push-Location $RepoRoot
try {
    if ($PrebuiltDll -and (Test-Path -LiteralPath $PrebuiltDll)) {
        $DllSrc = $PrebuiltDll
    } else {
        Invoke-Cargo "cargo test --offline --release -p gta6-ro"
        Invoke-Cargo "cargo build --offline --release -p gta6-ro"
        $DllSrc = Join-Path $RepoRoot "target\release\winmm.dll"
    }

    Invoke-AuthenticodeSign -FilePath $DllSrc

    $env:GTA6_RO_DLL = $DllSrc
    Invoke-Cargo "cargo test --offline --release -p gta6-ro-setup"
    Invoke-Cargo "cargo build --offline --release -p gta6-ro-setup"
    Remove-Item Env:GTA6_RO_DLL -ErrorAction SilentlyContinue
} finally {
    Pop-Location
}

$SetupBuilt = Join-Path $RepoRoot "target\release\GTA6-RO-Setup.exe"
if (-not (Test-Path -LiteralPath $SetupBuilt -PathType Leaf)) {
    throw "Nu am gasit executabilul compilat: $SetupBuilt"
}
Copy-Item -LiteralPath $SetupBuilt -Destination $SetupOutPath -Force
Invoke-AuthenticodeSign -FilePath $SetupOutPath

$setupHash = (Get-FileHash -LiteralPath $SetupOutPath -Algorithm SHA256).Hash.ToLower()
"$setupHash  GTA6-RO-Setup.exe" | Set-Content -LiteralPath "$SetupOutPath.sha256" -Encoding ascii
$setupSizeMB = [math]::Round((Get-Item -LiteralPath $SetupOutPath).Length / 1MB, 2)

# Build portable ZIP fallback as well (for Linux/Proton/manual power users)
if (Test-Path -LiteralPath $StageDir) { Remove-Item -LiteralPath $StageDir -Recurse -Force }
if (Test-Path -LiteralPath $ZipPath) { Remove-Item -LiteralPath $ZipPath -Force }

New-Item -ItemType Directory -Force -Path `
    "$StageDir\LarpCity_MiniXS_VictoryBogdy", `
    "$StageDir\VODKA_si_VODKA-RDNA\mods", `
    "$StageDir\tr_yama", `
    "$StageDir\scripts" | Out-Null

Copy-Item -LiteralPath $DllSrc -Destination "$StageDir\LarpCity_MiniXS_VictoryBogdy\winmm.dll" -Force
Copy-Item -LiteralPath $DllSrc -Destination "$StageDir\VODKA_si_VODKA-RDNA\mods\gta6_ro.dll" -Force
Copy-Item -Path "$RepoRoot\tr_yama\[0-9][0-9]_*.tsv" -Destination "$StageDir\tr_yama\" -Force
Copy-Item -LiteralPath "$RepoRoot\tr_yama\tr_yama.ini" -Destination "$StageDir\tr_yama\tr_yama.ini" -Force
Copy-Item -LiteralPath "$RepoRoot\scripts\install.ps1" -Destination "$StageDir\scripts\install.ps1" -Force
Copy-Item -LiteralPath "$RepoRoot\INSTALEAZA.cmd" -Destination "$StageDir\INSTALEAZA.cmd" -Force
Copy-Item -LiteralPath "$SetupOutPath" -Destination "$StageDir\GTA6-RO-Setup.exe" -Force
Copy-Item -LiteralPath "$RepoRoot\README.md" -Destination "$StageDir\README.md" -Force
if (Test-Path -LiteralPath "$RepoRoot\SECURITY_AND_ANTIVIRUS_REMEDIATION.md" -PathType Leaf) {
    Copy-Item -LiteralPath "$RepoRoot\SECURITY_AND_ANTIVIRUS_REMEDIATION.md" -Destination "$StageDir\SECURITY_AND_ANTIVIRUS_REMEDIATION.md" -Force
}
Copy-Item -LiteralPath "$RepoRoot\LICENSE" -Destination "$StageDir\LICENSE" -Force

# Release sanity guard: ensure zero raw English dumps or internal scripts enter the release archive
$forbidden = Get-ChildItem -Path $StageDir -Recurse -File | Where-Object {
    $_.Name -match '^(dump_en|full_en)\.tsv$|\.py$|\.log$|\.json$'
}
if ($forbidden) {
    Remove-Item -LiteralPath $StageDir -Recurse -Force
    throw "Forbidden file(s) matched release hygiene guard: $($forbidden.FullName -join ', ')"
}

# Generate SHA256SUMS.txt
$hashLines = @()
Get-ChildItem -Path $StageDir -Recurse -File | Sort-Object FullName | ForEach-Object {
    $rel = $_.FullName.Substring($StageDir.Length + 1).Replace('\', '/')
    $h = (Get-FileHash -LiteralPath $_.FullName -Algorithm SHA256).Hash.ToLower()
    $hashLines += "$h  $rel"
}
$hashLines | Set-Content -LiteralPath "$StageDir\SHA256SUMS.txt" -Encoding UTF8

$ProgressPreference = 'SilentlyContinue'
Compress-Archive -Path "$StageDir\*" -DestinationPath $ZipPath -CompressionLevel Optimal
Remove-Item -LiteralPath $StageDir -Recurse -Force

$zipHash = (Get-FileHash -LiteralPath $ZipPath -Algorithm SHA256).Hash.ToLower()
"$zipHash  GTA6-RO-$Version.zip" | Set-Content -LiteralPath "$ZipPath.sha256" -Encoding ascii
$zipSizeMB = [math]::Round((Get-Item -LiteralPath $ZipPath).Length / 1MB, 2)

Write-Host "Built Setup EXE : $SetupOutPath ($setupSizeMB MB) | SHA256: $setupHash"
Write-Host "Built Portable ZIP: $ZipPath ($zipSizeMB MB) | SHA256: $zipHash"
