<#
.SYNOPSIS
Installer universal GTA VI - Traducere Offline in Limba Romana (gta6-ro).

.DESCRIPTION
Instaleaza sau dezinstaleaza modul de localizare in romana fara modificarea fisierelor jocului:
- larp-more-better (v0.8.1+): winmm.dll + tr_yama\ in bin\
- VIctory-Bogdy (v2.4+ / v3.1+): winmm.dll + tr_yama\ langa victory-amd.exe / victory.exe
- VODKA / VODKA-RDNA: mods\gta6_ro.dll + mods\tr_yama\
- LarpCity / Clancy: winmm.dll + tr_yama\ in bin\ (sau Larp\bin\)
- MiniXS: winmm.dll + tr_yama\ langa MiniXS.exe

.EXAMPLE
.\scripts\install.ps1 -Variant VODKA -TargetDir "D:\Games\VODKA"
.EXAMPLE
.\scripts\install.ps1 -Variant LarpMoreBetter -TargetDir "D:\Games\larp-more-better"
.EXAMPLE
.\scripts\install.ps1 -Variant VODKA-RDNA -TargetDir "D:\Games\VODKA-RDNA" -Uninstall
#>
[CmdletBinding(SupportsShouldProcess = $true)]
param(
    [ValidateSet("Auto", "VODKA", "VODKA-RDNA", "VictoryBogdy", "Aura", "LarpMoreBetter", "Clancy", "LarpCity", "MiniXS", "Darner", "Leila")]
    [string]$Variant = "Auto",

    [string]$TargetDir = "",

    [string]$JunctionSource = "",

    [switch]$Uninstall
)

$ErrorActionPreference = "Stop"

$ScriptDir = $PSScriptRoot
# In ZIP release, install.ps1 can sit in scripts\ or root; handle both layouts cleanly
$PackageRoot = if ((Split-Path -Leaf $ScriptDir) -ieq "scripts") {
    Split-Path -Parent $ScriptDir
} else {
    $ScriptDir
}

function Find-SourceDll {
    param([string]$Mode)
    $candidates = if ($Mode -eq "mods") {
        @(
            (Join-Path $PackageRoot "VODKA_si_VODKA-RDNA\mods\gta6_ro.dll"),
            (Join-Path $PackageRoot "VODKA_mods\gta6_ro.dll"),
            (Join-Path $PackageRoot "target\release\winmm.dll")
        )
    } else {
        @(
            (Join-Path $PackageRoot "LarpCity_MiniXS_VictoryBogdy\winmm.dll"),
            (Join-Path $PackageRoot "LarpCity_si_MiniXS\winmm.dll"),
            (Join-Path $PackageRoot "target\release\winmm.dll")
        )
    }
    foreach ($c in $candidates) {
        if (Test-Path -LiteralPath $c -PathType Leaf) {
            return $c
        }
    }
    throw "Nu am gasit DLL-ul compilat in pachet. Descarca arhiva ZIP din Releases sau ruleaza 'cargo build --release' in radacina repo-ului."
}

function Resolve-TargetLayout {
    param(
        [string]$BaseDir,
        [string]$ChosenVariant
    )
    if (-not (Test-Path -LiteralPath $BaseDir -PathType Container)) {
        throw "Folderul tinta nu exista: $BaseDir"
    }

    $detected = $ChosenVariant
    if ($detected -eq "Auto") {
        if ((Test-Path -LiteralPath (Join-Path $BaseDir "vodka.exe")) -or (Test-Path -LiteralPath (Join-Path $BaseDir "vodka-continued.exe"))) {
            if (Test-Path -LiteralPath (Join-Path $BaseDir "GTA6-VODKA-RDNA-PC.exe")) {
                $detected = "VODKA-RDNA"
            } else {
                $detected = "VODKA"
            }
        } elseif ((Test-Path -LiteralPath (Join-Path $BaseDir "victory-amd.exe")) -or (Test-Path -LiteralPath (Join-Path $BaseDir "victory.exe"))) {
            $detected = "VictoryBogdy"
        } elseif ((Test-Path -LiteralPath (Join-Path $BaseDir "engine\aura.exe")) -or (Test-Path -LiteralPath (Join-Path $BaseDir "bin\aura.exe")) -or ((Test-Path -LiteralPath (Join-Path $BaseDir "aura.cmd")) -and (Test-Path -LiteralPath (Join-Path $BaseDir "Aura Launcher.exe")))) {
            $detected = "Aura"
        } elseif ((Test-Path -LiteralPath (Join-Path $BaseDir "Clancy Launcher.exe")) -or (Test-Path -LiteralPath (Join-Path $BaseDir "bin\clancy.exe")) -or (Test-Path -LiteralPath (Join-Path $BaseDir "clancy.exe"))) {
            $detected = "Clancy"
        } elseif (((Test-Path -LiteralPath (Join-Path $BaseDir "larp-launcher.exe")) -or (Test-Path -LiteralPath (Join-Path $BaseDir "lmb.toml"))) -and ((Test-Path -LiteralPath (Join-Path $BaseDir "bin\larp.exe")) -or (Test-Path -LiteralPath (Join-Path $BaseDir "bin\larp-znver5.exe")))) {
            $detected = "LarpMoreBetter"
        } elseif ((Test-Path -LiteralPath (Join-Path $BaseDir "larp.exe")) -or (Test-Path -LiteralPath (Join-Path $BaseDir "bin\larp.exe")) -or (Test-Path -LiteralPath (Join-Path $BaseDir "Larp\bin\larp.exe"))) {
            $detected = "LarpCity"
        } elseif (Test-Path -LiteralPath (Join-Path $BaseDir "MiniXS.exe")) {
            $detected = "MiniXS"
        } elseif ((Test-Path -LiteralPath (Join-Path $BaseDir "darner.exe")) -or (Test-Path -LiteralPath (Join-Path $BaseDir "game\darner.exe"))) {
            $detected = "Darner"
        } elseif ((Test-Path -LiteralPath (Join-Path $BaseDir "leila.exe")) -or (Test-Path -LiteralPath (Join-Path $BaseDir "game\leila.exe"))) {
            $detected = "Leila"
        } else {
            $isRawGame = (Test-Path -LiteralPath (Join-Path $BaseDir "AmericasLauncher.exe")) -or
                         (Test-Path -LiteralPath (Join-Path $BaseDir "game\game_scarlett_master.exe")) -or
                         (Test-Path -LiteralPath (Join-Path $BaseDir "game_scarlett_master.exe"))
            if ($isRawGame) {
                throw "Ai ales folderul cu fisierele jocului ('$BaseDir'), nu folderul portului! Alege folderul unde ai VODKA, VODKA-RDNA, victory-bogdy, Clancy, Larp sau MiniXS."
            }
            throw "Nu am gasit niciun port (VODKA, VODKA-RDNA, victory-bogdy, Clancy, Larp sau MiniXS) in '$BaseDir'."
        }
    }

    switch ($detected) {
        { $_ -in "VODKA", "VODKA-RDNA" } {
            $modsDir = Join-Path $BaseDir "mods"
            $cfgPath = Join-Path $BaseDir "launcher-config.json"
            if (Test-Path -LiteralPath $cfgPath -PathType Leaf) {
                try {
                    $cfgJson = Get-Content -LiteralPath $cfgPath -Raw | ConvertFrom-Json
                    if ($cfgJson.paths -and -not [string]::IsNullOrWhiteSpace($cfgJson.paths.modsDir)) {
                        $custom = $cfgJson.paths.modsDir.Trim()
                        $modsDir = if ([System.IO.Path]::IsPathRooted($custom)) { $custom } else { Join-Path $BaseDir $custom }
                    }
                } catch {}
            }
            return [PSCustomObject]@{
                Variant    = $detected
                DllMode    = "mods"
                DllDestDir = $modsDir
                DllName    = "gta6_ro.dll"
                TrDestDir  = (Join-Path $modsDir "tr_yama")
                Note       = "Porneste jocul normal (VODKA Launcher / VODKA Continued Launcher / GTA6-VODKA-PC.exe / play.ps1). Verifica sa nu fie debifate Native Mods."
            }
        }
        "Aura" {
            $modsDir = Join-Path $BaseDir "mods"
            return [PSCustomObject]@{
                Variant    = $detected
                DllMode    = "mods"
                DllDestDir = $modsDir
                DllName    = "gta6_ro.dll"
                TrDestDir  = (Join-Path $modsDir "tr_yama")
                Note       = "Porneste jocul din Aura Launcher.exe (sau aura.cmd). Modul este activ nativ in mods\gta6_ro.dll."
            }
        }
        "Clancy" {
            $binDir = if (Test-Path -LiteralPath (Join-Path $BaseDir "bin\clancy.exe")) {
                Join-Path $BaseDir "bin"
            } else {
                $BaseDir
            }
            return [PSCustomObject]@{
                Variant    = $detected
                DllMode    = "proxy"
                DllDestDir = $binDir
                DllName    = "winmm.dll"
                TrDestDir  = (Join-Path $binDir "tr_yama")
                Note       = "Porneste jocul din Clancy Launcher.exe / Clancy.cmd."
            }
        }
        "LarpMoreBetter" {
            $binDir = Join-Path $BaseDir "bin"
            return [PSCustomObject]@{
                Variant    = $detected
                DllMode    = "proxy"
                DllDestDir = $binDir
                DllName    = "winmm.dll"
                TrDestDir  = (Join-Path $binDir "tr_yama")
                Note       = "Porneste jocul normal din larp-launcher.exe."
            }
        }
        "LarpCity" {
            $binDir = if (Test-Path -LiteralPath (Join-Path $BaseDir "bin\larp.exe")) {
                Join-Path $BaseDir "bin"
            } elseif (Test-Path -LiteralPath (Join-Path $BaseDir "Larp\bin\larp.exe")) {
                Join-Path $BaseDir "Larp\bin"
            } else {
                $BaseDir
            }
            return [PSCustomObject]@{
                Variant    = $detected
                DllMode    = "proxy"
                DllDestDir = $binDir
                DllName    = "winmm.dll"
                TrDestDir  = (Join-Path $binDir "tr_yama")
                Note       = "Tine dezactivata optiunea MFG Unlocker din F10 cand folosesti winmm.dll in bin\."
            }
        }
        "VictoryBogdy" {
            $hasNativeMods = (Test-Path -LiteralPath (Join-Path $BaseDir "mods") -PathType Container) -or
                             (Test-Path -LiteralPath (Join-Path $BaseDir "scripts") -PathType Container) -or
                             (Test-Path -LiteralPath (Join-Path $BaseDir "appdata") -PathType Container)
            if ($hasNativeMods) {
                $modsDir = Join-Path $BaseDir "mods"
                return [PSCustomObject]@{
                    Variant    = $detected
                    DllMode    = "mods"
                    DllDestDir = $modsDir
                    DllName    = "gta6_ro.dll"
                    TrDestDir  = (Join-Path $modsDir "tr_yama")
                    Note       = "Instalare nativa VIctory-Bogdy (mods\gta6_ro.dll). Porneste jocul normal."
                }
            }
            return [PSCustomObject]@{
                Variant    = $detected
                DllMode    = "proxy"
                DllDestDir = $BaseDir
                DllName    = "winmm.dll"
                TrDestDir  = (Join-Path $BaseDir "tr_yama")
                Note       = "Instalare completa pentru VIctory-Bogdy (langa victory-amd.exe / victory.exe). Porneste jocul normal."
            }
        }
        "MiniXS" {
            return [PSCustomObject]@{
                Variant    = $detected
                DllMode    = "proxy"
                DllDestDir = $BaseDir
                DllName    = "winmm.dll"
                TrDestDir  = (Join-Path $BaseDir "tr_yama")
                Note       = "Porneste normal jocul din MiniXS.exe."
            }
        }
        "Darner" {
            $dest = if (Test-Path -LiteralPath (Join-Path $BaseDir "game\darner.exe")) { Join-Path $BaseDir "game" } else { $BaseDir }
            return [PSCustomObject]@{
                Variant    = $detected
                DllMode    = "proxy"
                DllDestDir = $dest
                DllName    = "winmm.dll"
                TrDestDir  = (Join-Path $dest "tr_yama")
                Note       = "Porneste jocul din AmericasLauncher.exe -> Darner (sau darner.exe)."
            }
        }
        "Leila" {
            $dest = if (Test-Path -LiteralPath (Join-Path $BaseDir "game\leila.exe")) { Join-Path $BaseDir "game" } else { $BaseDir }
            return [PSCustomObject]@{
                Variant    = $detected
                DllMode    = "proxy"
                DllDestDir = $dest
                DllName    = "winmm.dll"
                TrDestDir  = (Join-Path $dest "tr_yama")
                Note       = "Porneste jocul din AmericasLauncher.exe -> Leila (sau leila.exe)."
            }
        }
    }
}

if ([string]::IsNullOrWhiteSpace($TargetDir)) {
    Write-Host "=== GTA VI - Traducere in Limba Romana (gta6-ro) ===" -ForegroundColor Cyan
    $TargetDir = (Read-Host "Introdu calea folderului unde ai instalat portul (ex: D:\Games\VODKA-RDNA)").Trim('"', ' ')
}

$layout = Resolve-TargetLayout -BaseDir $TargetDir -ChosenVariant $Variant
$dllDestPath = Join-Path $layout.DllDestDir $layout.DllName
$trDestDir = $layout.TrDestDir

if ($Uninstall) {
    Write-Host "Dezinstalare gta6-ro ($($layout.Variant)) din: $TargetDir" -ForegroundColor Yellow
    if (Test-Path -LiteralPath $dllDestPath) {
        if ($PSCmdlet.ShouldProcess($dllDestPath, "Sterge DLL mod")) {
            Remove-Item -LiteralPath $dllDestPath -Force
            Write-Host "  Sters: $dllDestPath"
        }
    }
    if (Test-Path -LiteralPath $trDestDir) {
        $item = Get-Item -LiteralPath $trDestDir -Force
        if ($PSCmdlet.ShouldProcess($trDestDir, "Sterge folder / junction tr_yama")) {
            if ($item.LinkType) {
                # Sterge exclusiv junction-ul fara sa stearga folderul sursa
                cmd /c rmdir "`"$trDestDir`"" | Out-Null
            } else {
                Remove-Item -LiteralPath $trDestDir -Recurse -Force
            }
            Write-Host "  Sters: $trDestDir"
        }
    }
    Write-Host "Dezinstalare completa." -ForegroundColor Green
    return
}

$srcDll = Find-SourceDll -Mode $layout.DllMode
$srcTrDir = Join-Path $PackageRoot "tr_yama"
if ([string]::IsNullOrWhiteSpace($JunctionSource)) {
    if (-not (Test-Path -LiteralPath $srcTrDir -PathType Container)) {
        throw "Lipseste folderul sursa tr_yama din: $srcTrDir"
    }
    $tsvCount = (Get-ChildItem -LiteralPath $srcTrDir -Filter "*.tsv" -File | Where-Object { $_.Name -ne "dump_en.tsv" }).Count
    if ($tsvCount -eq 0) {
        throw "Folderul $srcTrDir nu contine fisiere .tsv de traducere."
    }
} elseif (-not (Test-Path -LiteralPath $JunctionSource -PathType Container)) {
    throw "Folderul -JunctionSource nu exista: $JunctionSource"
}

Write-Host "Instalare gta6-ro pentru [$($layout.Variant)]:" -ForegroundColor Cyan
Write-Host "  DLL -> $dllDestPath"
Write-Host "  RO  -> $trDestDir"

if ($PSCmdlet.ShouldProcess($layout.DllDestDir, "Instaleaza $($layout.DllName)")) {
    New-Item -ItemType Directory -Path $layout.DllDestDir -Force | Out-Null
    Copy-Item -LiteralPath $srcDll -Destination $dllDestPath -Force
}

if ($PSCmdlet.ShouldProcess($trDestDir, "Instaleaza fisierele tr_yama")) {
    if (Test-Path -LiteralPath $trDestDir) {
        $existing = Get-Item -LiteralPath $trDestDir -Force
        if ($existing.LinkType) {
            cmd /c rmdir "`"$trDestDir`"" | Out-Null
        } elseif (-not [string]::IsNullOrWhiteSpace($JunctionSource)) {
            Remove-Item -LiteralPath $trDestDir -Recurse -Force
        }
    }

    if (-not [string]::IsNullOrWhiteSpace($JunctionSource)) {
        $resolvedSrc = (Resolve-Path -LiteralPath $JunctionSource).Path
        cmd /c mklink /J "`"$trDestDir`"" "`"$resolvedSrc`"" | Out-Null
        if ($LASTEXITCODE -ne 0) { throw "Eroare la crearea NTFS Junction catre $resolvedSrc" }
        Write-Host "  NTFS Junction creat catre: $resolvedSrc"
    } else {
        New-Item -ItemType Directory -Path $trDestDir -Force | Out-Null
        Copy-Item -Path (Join-Path $srcTrDir "[0-9][0-9]_*.tsv") -Destination $trDestDir -Force
        $iniSrc = Join-Path $srcTrDir "tr_yama.ini"
        if (Test-Path -LiteralPath $iniSrc -PathType Leaf) {
            Copy-Item -LiteralPath $iniSrc -Destination (Join-Path $trDestDir "tr_yama.ini") -Force
        }
    }
}

Write-Host ""
Write-Host "Gata! $($layout.Note)" -ForegroundColor Green
Write-Host "Dupa prima pornire a jocului, verifica log-ul in: $(Join-Path $trDestDir 'tr_yama.log')"
