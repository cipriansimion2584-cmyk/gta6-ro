//! Port discovery, resolution, installation, 6-point diagnostics, and safe uninstall.

use std::collections::HashSet;
use std::fs;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use crate::archive_fmt::{ArchiveEntry, sha256};

const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
const DRIVE_FIXED: u32 = 3;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetLogicalDriveStringsW(nBufferLength: u32, lpBuffer: *mut u16) -> u32;
    fn GetDriveTypeW(lpRootPathName: *const u16) -> u32;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortVariant {
    VictoryBogdy,
    LarpMoreBetter,
    VodkaRdna,
    Vodka,
    Clancy,
    LarpCity,
    MiniXS,
    Darner,
    Leila,
}

impl PortVariant {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::VictoryBogdy => "VIctory-Bogdy",
            Self::LarpMoreBetter => "larp-more-better",
            Self::VodkaRdna => "VODKA-RDNA",
            Self::Vodka => "VODKA",
            Self::Clancy => "Clancy",
            Self::LarpCity => "LarpCity",
            Self::MiniXS => "MiniXS",
            Self::Darner => "Darner (AmericasLauncher)",
            Self::Leila => "Leila (AmericasLauncher)",
        }
    }

    pub fn post_install_note(self) -> &'static str {
        match self {
            Self::VictoryBogdy => "Porneste jocul normal (victory-amd.exe / victory.exe / JOACA.cmd). Traducerea este activa automat.",
            Self::LarpMoreBetter => "Porneste jocul normal din larp-launcher.exe (sau GTA6-LarpMoreBetter-PC.exe). Traducerea este activa automat.",
            Self::Vodka | Self::VodkaRdna => {
                "Daca pornesti din VODKA Launcher, verifica o data in tab-ul Mods sa fie bifat gta6_ro.dll."
            }
            Self::Clancy => "Porneste jocul normal din Clancy Launcher.exe / Clancy.cmd.",
            Self::LarpCity => "Important la LarpCity: tine dezactivat MFG Unlocker din tasta F10 cand folosesti winmm.dll.",
            Self::MiniXS => "Porneste jocul normal din MiniXS.exe.",
            Self::Darner => "Porneste jocul din AmericasLauncher.exe -> Darner (sau darner.exe). Traducerea este activa automat.",
            Self::Leila => "Porneste jocul din AmericasLauncher.exe -> Leila (sau leila.exe). Traducerea este activa automat.",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortTarget {
    pub variant: PortVariant,
    pub root_dir: PathBuf,
    pub dll_dir: PathBuf,
    pub dll_name: &'static str,
    pub tr_dir: PathBuf,
    pub port_exe: PathBuf,
}

impl PortTarget {
    pub fn dll_path(&self) -> PathBuf {
        self.dll_dir.join(self.dll_name)
    }

    pub fn log_path(&self) -> PathBuf {
        self.tr_dir.join("tr_yama.log")
    }

    pub fn ini_path(&self) -> PathBuf {
        self.tr_dir.join("tr_yama.ini")
    }

    pub fn tsv_count(&self) -> usize {
        count_numbered_tsv(&self.tr_dir)
    }

    pub fn is_installed(&self) -> bool {
        self.dll_path().is_file() && self.tsv_count() > 0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TsvCategory {
    pub filename: &'static str,
    pub label: &'static str,
    pub short_name: &'static str,
}

pub const TSV_CATEGORIES: [TsvCategory; 7] = [
    TsvCategory {
        filename: "06_story_subtitles.tsv",
        label: "Subtitrari poveste & cutscene-uri (249.710)",
        short_name: "Subtitrari",
    },
    TsvCategory {
        filename: "04_missions_gameplay.tsv",
        label: "Obiective & indicatii misiuni (8.134)",
        short_name: "Misiuni",
    },
    TsvCategory {
        filename: "01_ui_prompts.tsv",
        label: "Meniuri, setari, HUD & butoane (23.952)",
        short_name: "Meniuri/UI",
    },
    TsvCategory {
        filename: "02_gameplay_messages.tsv",
        label: "Mesaje SMS & tutoriale (10.709)",
        short_name: "Mesaje SMS",
    },
    TsvCategory {
        filename: "07_ped_dialogue.tsv",
        label: "Replici pietoni / strada (243.884)",
        short_name: "Pietoni",
    },
    TsvCategory {
        filename: "05_world_items_social.tsv",
        label: "Social media & obiecte (34.374)",
        short_name: "Social/Obiecte",
    },
    TsvCategory {
        filename: "03_world_articles.tsv",
        label: "Articole stiri & documente (1.368)",
        short_name: "Articole",
    },
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ResolveError {
    NotFound(PathBuf),
    RawGameFolder(PathBuf),
}

impl ResolveError {
    pub fn to_ro_message(&self) -> String {
        match self {
            Self::RawGameFolder(p) => format!(
                "Ai ales folderul cu fisierele brute ale jocului:\r\n{}\r\n\r\n\
                 Aici se afla game_scarlett_master.exe, NU folderul unui port (launcher).\r\n\
                 Alege folderul in care ai victory-amd.exe, larp-launcher.exe, vodka.exe, Clancy, Larp sau MiniXS.",
                p.display()
            ),
            Self::NotFound(p) => format!(
                "Nu am gasit niciun port compatibil (VIctory-Bogdy, larp-more-better, VODKA, VODKA-RDNA, Clancy, LarpCity sau MiniXS) in:\r\n{}",
                p.display()
            ),
        }
    }
}

#[derive(Debug, Clone)]
pub struct InstallReport {
    pub variant: PortVariant,
    pub dll_path: PathBuf,
    pub tr_dir: PathBuf,
    pub tsv_written: usize,
    pub active_labels: Vec<&'static str>,
    pub ini_preserved: bool,
    pub defender_blocked: bool,
    pub note: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckLevel {
    Ok,
    Warn,
    Error,
}

#[derive(Debug, Clone)]
pub struct DiagReport {
    pub overall: CheckLevel,
    pub summary: String,
    pub details: String,
}

fn has_file(dir: &Path, name: &str) -> bool {
    dir.join(name).is_file()
}

fn count_numbered_tsv(tr_dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(tr_dir) else {
        return 0;
    };
    entries
        .filter_map(|e| e.ok())
        .filter(|e| {
            let p = e.path();
            if !p.is_file() {
                return false;
            }
            let Some(name) = p.file_name().and_then(|n| n.to_str()) else {
                return false;
            };
            let b = name.as_bytes();
            b.len() > 6 && b[0].is_ascii_digit() && b[1].is_ascii_digit() && b[2] == b'_' && name.ends_with(".tsv")
        })
        .count()
}

fn is_reparse_point(path: &Path) -> bool {
    fs::symlink_metadata(path)
        .map(|m| (m.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT) != 0)
        .unwrap_or(false)
}

fn is_lmb_root(dir: &Path) -> bool {
    (has_file(dir, "larp-launcher.exe")
        || has_file(dir, "lmb.toml")
        || has_file(dir, "recomplauncher.json"))
        && (has_file(dir, "bin\\larp.exe") || has_file(dir, "bin\\larp-znver5.exe"))
}

fn lmb_target(root_dir: &Path) -> PortTarget {
    let dll_dir = root_dir.join("bin");
    let exe = if has_file(root_dir, "bin\\larp.exe") {
        root_dir.join("bin\\larp.exe")
    } else {
        root_dir.join("bin\\larp-znver5.exe")
    };
    PortTarget {
        variant: PortVariant::LarpMoreBetter,
        root_dir: root_dir.to_path_buf(),
        tr_dir: dll_dir.join("tr_yama"),
        dll_dir,
        dll_name: "winmm.dll",
        port_exe: exe,
    }
}

/// Resolves an exact port folder (does NOT climb parents).
pub fn resolve_port_dir(base_dir: &Path) -> Result<PortTarget, ResolveError> {
    if !base_dir.is_dir() {
        return Err(ResolveError::NotFound(base_dir.to_path_buf()));
    }

    if has_file(base_dir, "vodka.exe") {
        let variant = if has_file(base_dir, "GTA6-VODKA-RDNA-PC.exe") {
            PortVariant::VodkaRdna
        } else {
            PortVariant::Vodka
        };
        let mods = base_dir.join("mods");
        return Ok(PortTarget {
            variant,
            root_dir: base_dir.to_path_buf(),
            dll_dir: mods.clone(),
            dll_name: "gta6_ro.dll",
            tr_dir: mods.join("tr_yama"),
            port_exe: base_dir.join("vodka.exe"),
        });
    }

    if has_file(base_dir, "victory-amd.exe") || has_file(base_dir, "victory.exe") {
        let exe = if has_file(base_dir, "victory-amd.exe") {
            base_dir.join("victory-amd.exe")
        } else {
            base_dir.join("victory.exe")
        };
        return Ok(PortTarget {
            variant: PortVariant::VictoryBogdy,
            root_dir: base_dir.to_path_buf(),
            dll_dir: base_dir.to_path_buf(),
            dll_name: "winmm.dll",
            tr_dir: base_dir.join("tr_yama"),
            port_exe: exe,
        });
    }

    if has_file(base_dir, "Clancy Launcher.exe")
        || has_file(base_dir, "bin\\clancy.exe")
        || has_file(base_dir, "clancy.exe")
    {
        let (dll_dir, exe) = if has_file(base_dir, "bin\\clancy.exe") {
            (base_dir.join("bin"), base_dir.join("bin\\clancy.exe"))
        } else if has_file(base_dir, "clancy.exe") {
            (base_dir.to_path_buf(), base_dir.join("clancy.exe"))
        } else {
            (base_dir.to_path_buf(), base_dir.join("Clancy Launcher.exe"))
        };
        return Ok(PortTarget {
            variant: PortVariant::Clancy,
            root_dir: base_dir.to_path_buf(),
            tr_dir: dll_dir.join("tr_yama"),
            dll_dir,
            dll_name: "winmm.dll",
            port_exe: exe,
        });
    }

    if is_lmb_root(base_dir) {
        return Ok(lmb_target(base_dir));
    }

    if (has_file(base_dir, "larp.exe") || has_file(base_dir, "larp-znver5.exe"))
        && base_dir
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.eq_ignore_ascii_case("bin"))
    {
        if let Some(parent) = base_dir.parent() {
            if is_lmb_root(parent) {
                return Ok(lmb_target(parent));
            }
        }
    }

    if has_file(base_dir, "larp.exe")
        || has_file(base_dir, "bin\\larp.exe")
        || has_file(base_dir, "Larp\\bin\\larp.exe")
    {
        let (dll_dir, exe) = if has_file(base_dir, "Larp\\bin\\larp.exe") {
            (base_dir.join("Larp\\bin"), base_dir.join("Larp\\bin\\larp.exe"))
        } else if has_file(base_dir, "bin\\larp.exe") {
            (base_dir.join("bin"), base_dir.join("bin\\larp.exe"))
        } else {
            (base_dir.to_path_buf(), base_dir.join("larp.exe"))
        };
        return Ok(PortTarget {
            variant: PortVariant::LarpCity,
            root_dir: base_dir.to_path_buf(),
            tr_dir: dll_dir.join("tr_yama"),
            dll_dir,
            dll_name: "winmm.dll",
            port_exe: exe,
        });
    }

    if has_file(base_dir, "MiniXS.exe") {
        return Ok(PortTarget {
            variant: PortVariant::MiniXS,
            root_dir: base_dir.to_path_buf(),
            dll_dir: base_dir.to_path_buf(),
            dll_name: "winmm.dll",
            tr_dir: base_dir.join("tr_yama"),
            port_exe: base_dir.join("MiniXS.exe"),
        });
    }

    if has_file(base_dir, "darner.exe") || has_file(base_dir, "game\\darner.exe") {
        let (dll_dir, exe) = if has_file(base_dir, "game\\darner.exe") {
            (base_dir.join("game"), base_dir.join("game\\darner.exe"))
        } else {
            (base_dir.to_path_buf(), base_dir.join("darner.exe"))
        };
        return Ok(PortTarget {
            variant: PortVariant::Darner,
            root_dir: base_dir.to_path_buf(),
            tr_dir: dll_dir.join("tr_yama"),
            dll_dir,
            dll_name: "winmm.dll",
            port_exe: exe,
        });
    }

    if has_file(base_dir, "leila.exe") || has_file(base_dir, "game\\leila.exe") {
        let (dll_dir, exe) = if has_file(base_dir, "game\\leila.exe") {
            (base_dir.join("game"), base_dir.join("game\\leila.exe"))
        } else {
            (base_dir.to_path_buf(), base_dir.join("leila.exe"))
        };
        return Ok(PortTarget {
            variant: PortVariant::Leila,
            root_dir: base_dir.to_path_buf(),
            tr_dir: dll_dir.join("tr_yama"),
            dll_dir,
            dll_name: "winmm.dll",
            port_exe: exe,
        });
    }

    let is_raw_game = has_file(base_dir, "AmericasLauncher.exe")
        || has_file(base_dir, "game_scarlett_master.exe")
        || has_file(base_dir, "game\\game_scarlett_master.exe");
    if is_raw_game {
        return Err(ResolveError::RawGameFolder(base_dir.to_path_buf()));
    }

    Err(ResolveError::NotFound(base_dir.to_path_buf()))
}

/// Resolves either a selected `.exe` file or directory, checking up to 2 ancestor levels
/// so selecting `Larp\bin\larp.exe` or `bin\clancy.exe` resolves cleanly to the port root.
pub fn resolve_user_selection(selected: &Path) -> Result<PortTarget, ResolveError> {
    let start_dir = if selected.is_file() {
        selected.parent().unwrap_or(selected)
    } else {
        selected
    };

    let mut cur = Some(start_dir);
    for _ in 0..3 {
        if let Some(dir) = cur {
            match resolve_port_dir(dir) {
                Ok(t) => return Ok(t),
                Err(ResolveError::RawGameFolder(p)) => return Err(ResolveError::RawGameFolder(p)),
                Err(ResolveError::NotFound(_)) => cur = dir.parent(),
            }
        }
    }

    Err(ResolveError::NotFound(selected.to_path_buf()))
}

fn fixed_drives_only() -> Vec<PathBuf> {
    let mut buf = [0u16; 512];
    let len = unsafe { GetLogicalDriveStringsW(buf.len() as u32, buf.as_mut_ptr()) } as usize;
    let mut drives = Vec::new();
    if len == 0 || len >= buf.len() {
        return drives;
    }
    for slice in buf[..len].split(|&c| c == 0) {
        if slice.is_empty() {
            continue;
        }
        let mut wide_z = slice.to_vec();
        wide_z.push(0);
        let kind = unsafe { GetDriveTypeW(wide_z.as_ptr()) };
        if kind == DRIVE_FIXED {
            if let Ok(s) = String::from_utf16(slice) {
                drives.push(PathBuf::from(s));
            }
        }
    }
    drives
}

fn should_skip_scan_dir(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    matches!(
        lower.as_str(),
        "windows"
            | "programdata"
            | "$recycle.bin"
            | "system volume information"
            | "winsxs"
            | "node_modules"
            | ".git"
            | ".cargo"
            | "target"
            | "appdata"
            | "recovery"
            | "perflogs"
            | "msocache"
            | "intel"
            | "amd"
            | "nvidia"
            | "program files"
            | "program files (x86)"
    ) || lower.starts_with("gta6-saves-backup")
        || lower.starts_with('$')
}

fn scan_dir_recursive(
    dir: &Path,
    depth: u8,
    max_depth: u8,
    seen_roots: &mut HashSet<String>,
    found: &mut Vec<PortTarget>,
) {
    if let Ok(target) = resolve_port_dir(dir) {
        let key = target.root_dir.to_string_lossy().to_ascii_lowercase();
        if seen_roots.insert(key) {
            found.push(target);
        }
        // Do not descend inside a recognized port folder.
        return;
    }

    if depth >= max_depth {
        return;
    }

    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() || is_reparse_point(&path) {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if should_skip_scan_dir(name) {
            continue;
        }
        scan_dir_recursive(&path, depth + 1, max_depth, seen_roots, found);
    }
}

fn scan_common_locations(seen_roots: &mut HashSet<String>, found: &mut Vec<PortTarget>) {
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(parent) = exe_path.parent() {
            scan_dir_recursive(parent, 0, 1, seen_roots, found);
        }
    }

    if let Ok(profile) = std::env::var("USERPROFILE") {
        let prof = PathBuf::from(profile);
        for sub in ["Games", "Desktop", "Downloads"] {
            let p = prof.join(sub);
            if p.is_dir() {
                scan_dir_recursive(&p, 0, 2, seen_roots, found);
            }
        }
    }

    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        let americas = PathBuf::from(local_app).join("AmericasLauncher");
        if americas.is_dir() {
            scan_dir_recursive(&americas, 0, 2, seen_roots, found);
            let custom_rel = americas.join("sources").join("custom").join("target").join("release");
            if custom_rel.is_dir() {
                scan_dir_recursive(&custom_rel, 0, 1, seen_roots, found);
            }
        }
    }

    for drive_root in ["C:\\", "D:\\"] {
        let drive = PathBuf::from(drive_root);
        for priority in ["Games", "Jocuri", "GTA6", "GTA VI"] {
            let p = drive.join(priority);
            if p.is_dir() {
                scan_dir_recursive(&p, 0, 2, seen_roots, found);
            }
        }
    }
}

/// Scans only standard, explicitly disclosed game folders (no broad drive enumeration on startup).
pub fn scan_common_ports() -> Vec<PortTarget> {
    let mut seen_roots = HashSet::new();
    let mut found = Vec::new();
    scan_common_locations(&mut seen_roots, &mut found);
    found.sort_by(|a, b| {
        a.variant
            .display_name()
            .cmp(b.variant.display_name())
            .then_with(|| a.root_dir.cmp(&b.root_dir))
    });
    found
}

/// Optional explicit scan across fixed local drives (never scans removable USB drives).
pub fn scan_for_ports() -> Vec<PortTarget> {
    let mut seen_roots = HashSet::new();
    let mut found = Vec::new();
    scan_common_locations(&mut seen_roots, &mut found);

    for drive in fixed_drives_only() {
        for priority in ["Games", "Jocuri", "GTA6", "GTA VI"] {
            let p = drive.join(priority);
            if p.is_dir() {
                scan_dir_recursive(&p, 0, 3, &mut seen_roots, &mut found);
            }
        }
        scan_dir_recursive(&drive, 0, 2, &mut seen_roots, &mut found);
    }

    found.sort_by(|a, b| {
        a.variant
            .display_name()
            .cmp(b.variant.display_name())
            .then_with(|| a.root_dir.cmp(&b.root_dir))
    });
    found
}

/// Installs or updates the translation DLL and TSV files in `target`, preserving saves and junctions.
pub fn install_to_port(target: &PortTarget, entries: &[ArchiveEntry]) -> Result<InstallReport, String> {
    install_to_port_with_progress(target, entries, |_, _| {})
}

/// Installs or updates the translation files while emitting `(percent, status_message)` progress updates.
pub fn install_to_port_with_progress<F: FnMut(u8, &str)>(
    target: &PortTarget,
    entries: &[ArchiveEntry],
    on_progress: F,
) -> Result<InstallReport, String> {
    let all: Vec<&'static str> = TSV_CATEGORIES.iter().map(|c| c.filename).collect();
    install_to_port_selective(target, entries, &all, on_progress)
}

/// Installs only the selected `.tsv` categories into `target` and removes any unchecked categories.
pub fn install_to_port_selective<F: FnMut(u8, &str)>(
    target: &PortTarget,
    entries: &[ArchiveEntry],
    selected_files: &[&str],
    mut on_progress: F,
) -> Result<InstallReport, String> {
    let selected_cats: Vec<TsvCategory> = TSV_CATEGORIES
        .iter()
        .copied()
        .filter(|c| selected_files.contains(&c.filename))
        .collect();
    if selected_cats.is_empty() {
        return Err("Selecteaza cel putin o categorie de traducere inainte de instalare.".to_string());
    }

    on_progress(20, "Pregatire foldere de instalare...");
    fs::create_dir_all(&target.dll_dir)
        .map_err(|e| format!("Nu pot crea folderul {}: {e}", target.dll_dir.display()))?;

    if !target.tr_dir.exists() {
        fs::create_dir_all(&target.tr_dir)
            .map_err(|e| format!("Nu pot crea folderul {}: {e}", target.tr_dir.display()))?;
    }

    let dll_entry = entries
        .iter()
        .find(|e| e.path == "winmm.dll")
        .ok_or_else(|| "Pachetul intern nu contine winmm.dll.".to_string())?;

    on_progress(32, &format!("Se scrie {}...", target.dll_name));
    let dll_dest = target.dll_path();
    fs::write(&dll_dest, &dll_entry.data).map_err(|e| {
        format!(
            "Nu pot scrie {}. Inchide jocul daca ruleaza in fundal! ({e})",
            dll_dest.display()
        )
    })?;

    let mut tsv_written = 0usize;
    let mut ini_preserved = false;
    let total_sel = selected_cats.len();

    // Remove previously installed TSV categories that the user unchecked cleanly.
    for cat in &TSV_CATEGORIES {
        if !selected_files.contains(&cat.filename) {
            let old_file = target.tr_dir.join(cat.filename);
            if old_file.is_file() {
                let _ = fs::remove_file(&old_file);
            }
        }
    }

    for entry in entries {
        let Some(rel) = entry.path.strip_prefix("tr_yama/") else {
            continue;
        };
        let dest = target.tr_dir.join(rel);
        if rel.eq_ignore_ascii_case("tr_yama.ini") {
            if dest.is_file() {
                ini_preserved = true;
                continue;
            }
            fs::write(&dest, &entry.data)
                .map_err(|e| format!("Nu pot scrie {}: {e}", dest.display()))?;
            continue;
        }
        if rel.ends_with(".tsv") {
            if !selected_files.contains(&rel) {
                continue;
            }
            fs::write(&dest, &entry.data)
                .map_err(|e| format!("Nu pot scrie {}: {e}", dest.display()))?;
            tsv_written += 1;
            let pct = 35 + ((tsv_written.min(total_sel) * 50) / total_sel.max(1)) as u8;
            on_progress(
                pct,
                &format!("Se copiaza traducerile ({tsv_written}/{total_sel} categorii)..."),
            );
        } else {
            fs::write(&dest, &entry.data)
                .map_err(|e| format!("Nu pot scrie {}: {e}", dest.display()))?;
        }
    }

    on_progress(92, "Verificare integritate SHA-256 & protectie Antivirus...");
    // Wait briefly so Windows Defender real-time scan runs, then verify DLL wasn't quarantined.
    thread::sleep(Duration::from_millis(350));
    let defender_blocked = match fs::read(&dll_dest) {
        Ok(bytes) => sha256(&bytes) != dll_entry.sha256,
        Err(_) => true,
    };
    on_progress(100, "Instalare finalizata!");

    Ok(InstallReport {
        variant: target.variant,
        dll_path: dll_dest,
        tr_dir: target.tr_dir.clone(),
        tsv_written,
        active_labels: selected_cats.into_iter().map(|c| c.short_name).collect(),
        ini_preserved,
        defender_blocked,
        note: target.variant.post_install_note(),
    })
}

/// Runs a 6-point diagnostic check on the target installation.
pub fn diagnose_port(target: &PortTarget, expected_dll_sha: Option<[u8; 32]>) -> DiagReport {
    let mut lines = Vec::new();
    let mut has_error = false;
    let mut has_warn = false;

    // 1. Port executable
    if target.port_exe.is_file() {
        lines.push(format!("[OK] Port detectat: {} ({})", target.variant.display_name(), target.port_exe.display()));
    } else {
        has_error = true;
        lines.push(format!("[EROARE] Lipseste executabilul portului: {}", target.port_exe.display()));
    }

    // 2. DLL presence & SHA-256 verification
    let dll_path = target.dll_path();
    match fs::read(&dll_path) {
        Ok(bytes) => {
            let actual = sha256(&bytes);
            if let Some(exp) = expected_dll_sha {
                if actual == exp {
                    lines.push(format!("[OK] DLL prezent si actualizat (SHA-256 valid): {}", dll_path.display()));
                } else {
                    has_warn = true;
                    lines.push(format!("[ATENTIE] DLL gasit, dar e o versiune mai veche: {} (apasa INSTALEAZA / ACTUALIZEAZA)", dll_path.display()));
                }
            } else {
                lines.push(format!("[OK] DLL prezent: {} ({} KB)", dll_path.display(), bytes.len() / 1024));
            }
        }
        Err(_) => {
            has_error = true;
            lines.push(format!(
                "[EROARE] Lipseste {}! Verifica in Windows Security -> Protection history daca fisierul a fost blocat si verifica SHA-256-ul oficial al release-ului.",
                dll_path.display()
            ));
        }
    }

    // 3. Translations (full 7/7 or intentional selective subset)
    let active_names: Vec<&'static str> = TSV_CATEGORIES
        .iter()
        .filter(|c| target.tr_dir.join(c.filename).is_file())
        .map(|c| c.short_name)
        .collect();
    let tsvs = active_names.len();
    let junction_tag = if is_reparse_point(&target.tr_dir) { " (NTFS Junction)" } else { "" };
    if tsvs == 7 {
        lines.push(format!("[OK] Traduceri complete: 7/7 fisiere TSV in {}{}", target.tr_dir.display(), junction_tag));
    } else if tsvs > 0 {
        lines.push(format!(
            "[OK] Traducere selectiva activa ({tsvs}/7 categorii: {}) in {}{}",
            active_names.join(", "),
            target.tr_dir.display(),
            junction_tag
        ));
    } else {
        has_error = true;
        lines.push(format!("[EROARE] Lipsesc fisierele de traducere (0/7) in {}. Apasa INSTALEAZA.", target.tr_dir.display()));
    }

    // 4. Config file tr_yama.ini
    let ini_path = target.ini_path();
    match fs::read_to_string(&ini_path) {
        Ok(txt) => {
            let disabled = txt
                .lines()
                .any(|l| l.trim().to_ascii_lowercase().starts_with("enabled") && l.contains("false"));
            if disabled {
                has_error = true;
                lines.push(format!("[EROARE] In {} este setat enabled = false! Schimba pe enabled = true.", ini_path.display()));
            } else {
                lines.push("[OK] Configuratie tr_yama.ini valida (enabled = true).".to_string());
            }
        }
        Err(_) => {
            has_warn = true;
            lines.push("[ATENTIE] Lipseste tr_yama.ini (se folosesc setarile implicite active).".to_string());
        }
    }

    // 5. Runtime log analysis
    let log_path = target.log_path();
    match fs::read_to_string(&log_path) {
        Ok(log) => {
            let hook_ok = log.contains("hook installed");
            let served = log.contains("first Romanian translation served");
            if hook_ok && served {
                lines.push("[OK] Log joc (tr_yama.log): hook activ si traduceri servite in joc.".to_string());
            } else if hook_ok {
                has_warn = true;
                lines.push("[ATENTIE] Log joc: hook instalat, dar jocul nu a cerut inca texte sau a iesit devreme.".to_string());
            } else {
                has_warn = true;
                lines.push(format!("[ATENTIE] Log gasit ({}), dar lipseste confirmarea hook-ului.", log_path.display()));
            }
        }
        Err(_) => {
            has_warn = true;
            lines.push("[INFO] tr_yama.log nu exista inca (apare automat dupa ce pornesti jocul prima data).".to_string());
        }
    }

    // 6. Port-specific launcher checks & tips
    if matches!(target.variant, PortVariant::Vodka | PortVariant::VodkaRdna) {
        let cfg_path = target.root_dir.join("launcher-config.json");
        if let Ok(cfg) = fs::read_to_string(&cfg_path) {
            if cfg.contains("\"disableNativeMods\": true") {
                has_error = true;
                lines.push(
                    "[EROARE] In launcher-config.json este setat disableNativeMods = true! Activeaza native mods din VODKA Launcher.".to_string(),
                );
            }
        }
    }
    lines.push(format!("[SFAT PORT] {}", target.variant.post_install_note()));

    let (overall, summary) = if has_error {
        (CheckLevel::Error, "Probleme detectate — modul NU este pregatit. Vezi detaliile de mai jos.".to_string())
    } else if has_warn {
        (CheckLevel::Warn, "Instalare prezenta cu atentionari minore (vezi detaliile).".to_string())
    } else {
        (CheckLevel::Ok, "Totul este functional! Traducerea GTA6-RO este instalata si confirmata.".to_string())
    };

    DiagReport {
        overall,
        summary,
        details: lines.join("\r\n"),
    }
}

/// Removes mod DLL and `tr_yama` safely (removes only junction link if reparse point).
pub fn uninstall_from_port(target: &PortTarget) -> Result<String, String> {
    let mut actions = Vec::new();
    let dll = target.dll_path();
    if dll.is_file() {
        fs::remove_file(&dll)
            .map_err(|e| format!("Nu pot sterge {}. Inchide jocul mai intai! ({e})", dll.display()))?;
        actions.push(format!("Sters DLL: {}", dll.display()));
    }
    if target.tr_dir.exists() {
        if is_reparse_point(&target.tr_dir) {
            fs::remove_dir(&target.tr_dir)
                .map_err(|e| format!("Nu pot sterge junction-ul {}: {e}", target.tr_dir.display()))?;
            actions.push(format!("Sters junction: {}", target.tr_dir.display()));
        } else {
            fs::remove_dir_all(&target.tr_dir)
                .map_err(|e| format!("Nu pot sterge folderul {}: {e}", target.tr_dir.display()))?;
            actions.push(format!("Sters folder traduceri: {}", target.tr_dir.display()));
        }
    }
    if actions.is_empty() {
        Ok("Modul nu era instalat in acest folder.".to_string())
    } else {
        Ok(actions.join("\r\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archive_fmt::pack_entries;

    fn temp_dir(name: &str) -> PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!("gta6_ro_test_{}_{}", name, std::process::id()));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn detects_raw_game_folder_error() {
        let d = temp_dir("raw");
        fs::write(d.join("game_scarlett_master.exe"), b"mz").unwrap();
        let res = resolve_user_selection(&d);
        assert!(matches!(res, Err(ResolveError::RawGameFolder(_))));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn resolves_larp_exe_from_nested_bin() {
        let d = temp_dir("larp");
        let bin = d.join("Larp").join("bin");
        fs::create_dir_all(&bin).unwrap();
        let exe = bin.join("larp.exe");
        fs::write(&exe, b"mz").unwrap();
        let t = resolve_user_selection(&exe).unwrap();
        assert_eq!(t.variant, PortVariant::LarpCity);
        assert_eq!(t.dll_path(), bin.join("winmm.dll"));
        assert_eq!(t.tr_dir, bin.join("tr_yama"));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn resolves_larp_more_better_launcher_and_bin() {
        let d = temp_dir("lmb");
        let bin = d.join("bin");
        fs::create_dir_all(&bin).unwrap();
        let launcher = d.join("larp-launcher.exe");
        let larp_exe = bin.join("larp.exe");
        fs::write(&launcher, b"mz").unwrap();
        fs::write(&larp_exe, b"mz").unwrap();
        let t1 = resolve_user_selection(&launcher).unwrap();
        let t2 = resolve_user_selection(&larp_exe).unwrap();
        assert_eq!(t1.variant, PortVariant::LarpMoreBetter);
        assert_eq!(t2.variant, PortVariant::LarpMoreBetter);
        assert_eq!(t1.dll_path(), bin.join("winmm.dll"));
        assert_eq!(t1.tr_dir, bin.join("tr_yama"));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn resolves_darner_from_americas_launcher_game_dir() {
        let d = temp_dir("darner");
        let game = d.join("game");
        fs::create_dir_all(&game).unwrap();
        fs::write(d.join("AmericasLauncher.exe"), b"mz").unwrap();
        let exe = game.join("darner.exe");
        fs::write(&exe, b"mz").unwrap();
        fs::write(game.join("game_scarlett_master.exe"), b"mz").unwrap();
        let t = resolve_user_selection(&d).unwrap();
        assert_eq!(t.variant, PortVariant::Darner);
        assert_eq!(t.dll_path(), game.join("winmm.dll"));
        assert_eq!(t.tr_dir, game.join("tr_yama"));
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn install_diagnose_and_uninstall_roundtrip() {
        let d = temp_dir("vb");
        fs::write(d.join("victory-amd.exe"), b"mz").unwrap();
        let target = resolve_port_dir(&d).unwrap();
        assert_eq!(target.variant, PortVariant::VictoryBogdy);

        let dummy_dll = b"dummy_dll_bytes";
        let blob = pack_entries(&[
            ("winmm.dll", dummy_dll),
            ("tr_yama/01_ui_prompts.tsv", b"a\tb\n"),
            ("tr_yama/02_gameplay_messages.tsv", b"a\tb\n"),
            ("tr_yama/03_world_articles.tsv", b"a\tb\n"),
            ("tr_yama/04_missions_gameplay.tsv", b"a\tb\n"),
            ("tr_yama/05_world_items_social.tsv", b"a\tb\n"),
            ("tr_yama/06_story_subtitles.tsv", b"a\tb\n"),
            ("tr_yama/07_ped_dialogue.tsv", b"a\tb\n"),
            ("tr_yama/tr_yama.ini", b"enabled = true\n"),
        ]);
        let entries = crate::archive_fmt::unpack_entries(&blob).unwrap();
        let rep = install_to_port(&target, &entries).unwrap();
        assert!(!rep.defender_blocked);
        assert_eq!(rep.tsv_written, 7);
        assert!(target.is_installed());

        fs::write(
            target.log_path(),
            "[gta6-ro] hook installed\n[gta6-ro] first Romanian translation served\n",
        )
        .unwrap();
        let diag = diagnose_port(&target, Some(sha256(dummy_dll)));
        assert_eq!(diag.overall, CheckLevel::Ok);

        uninstall_from_port(&target).unwrap();
        assert!(!target.dll_path().exists());
        assert!(!target.tr_dir.exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn selective_install_removes_unchecked_and_diagnoses_ok() {
        let d = temp_dir("sel");
        fs::write(d.join("vodka.exe"), b"mz").unwrap();
        let target = resolve_port_dir(&d).unwrap();
        assert_eq!(target.variant, PortVariant::Vodka);

        let dummy_dll = b"dummy_vodka_dll";
        let blob = pack_entries(&[
            ("winmm.dll", dummy_dll),
            ("tr_yama/01_ui_prompts.tsv", b"a\tb\n"),
            ("tr_yama/02_gameplay_messages.tsv", b"a\tb\n"),
            ("tr_yama/03_world_articles.tsv", b"a\tb\n"),
            ("tr_yama/04_missions_gameplay.tsv", b"a\tb\n"),
            ("tr_yama/05_world_items_social.tsv", b"a\tb\n"),
            ("tr_yama/06_story_subtitles.tsv", b"a\tb\n"),
            ("tr_yama/07_ped_dialogue.tsv", b"a\tb\n"),
            ("tr_yama/tr_yama.ini", b"enabled = true\n"),
        ]);
        let entries = crate::archive_fmt::unpack_entries(&blob).unwrap();

        // First install all 7
        install_to_port(&target, &entries).unwrap();
        assert_eq!(target.tsv_count(), 7);

        // Re-install only Subtitles + Missions -> removes the other 5 TSVs cleanly
        let rep = install_to_port_selective(
            &target,
            &entries,
            &["06_story_subtitles.tsv", "04_missions_gameplay.tsv"],
            |_, _| {},
        )
        .unwrap();
        assert_eq!(rep.tsv_written, 2);
        assert_eq!(target.tsv_count(), 2);
        assert!(target.tr_dir.join("06_story_subtitles.tsv").is_file());
        assert!(target.tr_dir.join("04_missions_gameplay.tsv").is_file());
        assert!(!target.tr_dir.join("01_ui_prompts.tsv").exists());

        fs::write(
            target.log_path(),
            "[gta6-ro] hook installed\n[gta6-ro] first Romanian translation served\n",
        )
        .unwrap();
        let diag = diagnose_port(&target, Some(sha256(dummy_dll)));
        assert_eq!(diag.overall, CheckLevel::Ok);
        assert!(diag.details.contains("2/7 categorii"));

        let _ = fs::remove_dir_all(&d);
    }
}
