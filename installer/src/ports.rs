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
const TH32CS_SNAPPROCESS: u32 = 0x0000_0002;
const INVALID_HANDLE_VALUE: isize = -1;

#[repr(C)]
struct ProcessEntry32W {
    dw_size: u32,
    cnt_usage: u32,
    th32_process_id: u32,
    th32_default_heap_id: usize,
    th32_module_id: u32,
    cnt_threads: u32,
    th32_parent_process_id: u32,
    pc_pri_class_base: i32,
    dw_flags: u32,
    sz_exe_file: [u16; 260],
}

#[cfg(target_arch = "x86_64")]
const _: () = assert!(std::mem::size_of::<ProcessEntry32W>() == 568);

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetLogicalDriveStringsW(nBufferLength: u32, lpBuffer: *mut u16) -> u32;
    fn GetDriveTypeW(lpRootPathName: *const u16) -> u32;
    fn CreateToolhelp32Snapshot(dwFlags: u32, th32ProcessID: u32) -> isize;
    fn Process32FirstW(hSnapshot: isize, lppe: *mut ProcessEntry32W) -> i32;
    fn Process32NextW(hSnapshot: isize, lppe: *mut ProcessEntry32W) -> i32;
    fn CloseHandle(hObject: isize) -> i32;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortVariant {
    VictoryBogdy,
    LarpMoreBetter,
    VodkaRdna,
    Vodka,
    Aura,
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
            Self::Aura => "AURA",
            Self::Clancy => "Clancy",
            Self::LarpCity => "LarpCity",
            Self::MiniXS => "MiniXS",
            Self::Darner => "Darner (AmericasLauncher)",
            Self::Leila => "Leila (AmericasLauncher)",
        }
    }

    pub fn post_install_note(self) -> &'static str {
        match self {
            Self::VictoryBogdy => "Porneste jocul normal (VIctory-Bogdy-Launcher.exe / PLAY.cmd / JUGAR.cmd / victory-amd.exe). Traducerea este activa automat.",
            Self::LarpMoreBetter => "Porneste jocul normal din larp-launcher.exe (sau GTA6-LarpMoreBetter-PC.exe). Traducerea este activa automat.",
            Self::Vodka | Self::VodkaRdna => {
                "Porneste jocul normal (VODKA Launcher / VODKA Continued Launcher / GTA6-VODKA-PC.exe / play.ps1). Verifica doar sa nu fie debifate Native Mods."
            }
            Self::Aura => "Porneste jocul din Aura Launcher.exe (sau aura.cmd). Modul este activ nativ in mods\\gta6_ro.dll.",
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
                "Nu am gasit niciun port compatibil (VIctory-Bogdy, larp-more-better, VODKA, VODKA-RDNA, AURA, Clancy, LarpCity sau MiniXS) in:\r\n{}",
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
    pub migrated_legacy: bool,
    pub defender_blocked: bool,
    pub note: String,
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

fn path_key(p: &Path) -> String {
    p.to_string_lossy()
        .trim_end_matches(['\\', '/'])
        .to_ascii_lowercase()
}

fn extract_json_string(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let mut search_from = 0usize;
    while let Some(rel_idx) = json[search_from..].find(&needle) {
        let after_key = search_from + rel_idx + needle.len();
        let rest = json[after_key..].trim_start();
        let Some(after_colon) = rest.strip_prefix(':') else {
            search_from = after_key;
            continue;
        };
        let val_start = after_colon.trim_start();
        let Some(quoted) = val_start.strip_prefix('"') else {
            search_from = after_key;
            continue;
        };
        let mut out = String::new();
        let mut chars = quoted.chars();
        while let Some(c) = chars.next() {
            match c {
                '"' => return Some(out),
                '\\' => match chars.next() {
                    Some('\\') => out.push('\\'),
                    Some('/') => out.push('/'),
                    Some('"') => out.push('"'),
                    Some('n') => out.push('\n'),
                    Some('r') => out.push('\r'),
                    Some('t') => out.push('\t'),
                    Some(other) => {
                        out.push('\\');
                        out.push(other);
                    }
                    None => break,
                },
                other => out.push(other),
            }
        }
        return None;
    }
    None
}

fn extract_json_bool(json: &str, key: &str) -> Option<bool> {
    let needle = format!("\"{key}\"");
    let idx = json.find(&needle)?;
    let rest = json[idx + needle.len()..].trim_start().strip_prefix(':')?.trim_start();
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn vodka_config_candidates(root_dir: &Path) -> Vec<PathBuf> {
    let mut out = vec![root_dir.join("launcher-config.json")];
    if let Ok(app) = std::env::var("APPDATA") {
        let app_dir = PathBuf::from(&app);
        out.push(app_dir.join("app.skuza.vodka").join("launcher-config.json"));
        out.push(app_dir.join("app.vglalala.vodka-rdna").join("launcher-config.json"));
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        out.push(PathBuf::from(local).join("app.skuza.vodka").join("launcher-config.json"));
    }
    let user_data_rdna = PathBuf::from(r"F:\UserData\vodka-rdna-launcher\launcher-config.json");
    if user_data_rdna.is_file() {
        out.push(user_data_rdna);
    }
    out
}

fn vodka_matching_configs(root_dir: &Path) -> Vec<(PathBuf, String)> {
    let root_norm = path_key(root_dir);
    let mut matched = Vec::new();
    for cfg_path in vodka_config_candidates(root_dir) {
        let Ok(txt) = fs::read_to_string(&cfg_path) else {
            continue;
        };
        let is_local = cfg_path.parent().is_some_and(|p| path_key(p) == root_norm);
        let points_here = extract_json_string(&txt, "larpExe").is_some_and(|exe| {
            Path::new(&exe)
                .parent()
                .is_some_and(|p| path_key(p) == root_norm)
        });
        if is_local || points_here {
            matched.push((cfg_path, txt));
        }
    }
    matched
}

fn vodka_mods_dir(root_dir: &Path) -> PathBuf {
    for (_, txt) in vodka_matching_configs(root_dir) {
        if let Some(custom) = extract_json_string(&txt, "modsDir") {
            let trimmed = custom.trim();
            if !trimmed.is_empty() {
                let p = PathBuf::from(trimmed);
                return if p.is_absolute() { p } else { root_dir.join(p) };
            }
        }
    }
    root_dir.join("mods")
}

fn victory_supports_native_mods(base_dir: &Path) -> bool {
    base_dir.join("mods").is_dir()
        || base_dir.join("scripts").is_dir()
        || base_dir.join("appdata").is_dir()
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

    if has_file(base_dir, "vodka.exe")
        || has_file(base_dir, "vodka-znver5.exe")
        || has_file(base_dir, "vodka-continued.exe")
    {
        let is_rdna = has_file(base_dir, "GTA6-VODKA-RDNA-PC.exe")
            || has_file(base_dir, "GTA6-VODKA-RDNA-TV.exe")
            || fs::read_to_string(base_dir.join("play.ps1"))
                .is_ok_and(|s| s.to_ascii_lowercase().contains("vodka-rdna"));
        let variant = if is_rdna {
            PortVariant::VodkaRdna
        } else {
            PortVariant::Vodka
        };
        let mods = vodka_mods_dir(base_dir);
        let exe = if has_file(base_dir, "vodka-continued.exe") {
            base_dir.join("vodka-continued.exe")
        } else if has_file(base_dir, "vodka.exe") {
            base_dir.join("vodka.exe")
        } else {
            base_dir.join("vodka-znver5.exe")
        };
        return Ok(PortTarget {
            variant,
            root_dir: base_dir.to_path_buf(),
            dll_dir: mods.clone(),
            dll_name: "gta6_ro.dll",
            tr_dir: mods.join("tr_yama"),
            port_exe: exe,
        });
    }

    if has_file(base_dir, "victory-amd.exe") || has_file(base_dir, "victory.exe") {
        let exe = if has_file(base_dir, "victory-amd.exe") {
            base_dir.join("victory-amd.exe")
        } else {
            base_dir.join("victory.exe")
        };
        let (dll_dir, dll_name) = if victory_supports_native_mods(base_dir) {
            (base_dir.join("mods"), "gta6_ro.dll")
        } else {
            (base_dir.to_path_buf(), "winmm.dll")
        };
        return Ok(PortTarget {
            variant: PortVariant::VictoryBogdy,
            root_dir: base_dir.to_path_buf(),
            tr_dir: dll_dir.join("tr_yama"),
            dll_dir,
            dll_name,
            port_exe: exe,
        });
    }

    if has_file(base_dir, "engine\\aura.exe")
        || has_file(base_dir, "bin\\aura.exe")
        || (has_file(base_dir, "aura.cmd")
            && (has_file(base_dir, "Aura Launcher.exe") || has_file(base_dir, "bin\\launch-aura.ps1")))
    {
        let exe = if has_file(base_dir, "engine\\aura.exe") {
            base_dir.join("engine\\aura.exe")
        } else if has_file(base_dir, "bin\\aura.exe") {
            base_dir.join("bin\\aura.exe")
        } else {
            base_dir.join("Aura Launcher.exe")
        };
        let mods = base_dir.join("mods");
        return Ok(PortTarget {
            variant: PortVariant::Aura,
            root_dir: base_dir.to_path_buf(),
            dll_dir: mods.clone(),
            dll_name: "gta6_ro.dll",
            tr_dir: mods.join("tr_yama"),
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
    for _ in 0..4 {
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

fn try_register_selection(
    candidate: &Path,
    seen_roots: &mut HashSet<String>,
    found: &mut Vec<PortTarget>,
) {
    if !candidate.exists() {
        return;
    }
    if let Ok(target) = resolve_user_selection(candidate) {
        let key = path_key(&target.root_dir);
        if seen_roots.insert(key) {
            found.push(target);
        }
    }
}

fn extract_lnk_drive_paths(bytes: &[u8]) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let is_valid_char = |b: u8| -> bool {
        b >= 0x20 && b != 0x7f && !matches!(b, b'<' | b'>' | b'"' | b'|' | b'?' | b'*')
    };

    // ASCII `X:\...`
    let mut i = 0usize;
    while i + 4 < bytes.len() {
        if bytes[i].is_ascii_alphabetic() && bytes[i + 1] == b':' && bytes[i + 2] == b'\\' {
            let mut j = i + 3;
            while j < bytes.len() && is_valid_char(bytes[j]) && j - i < 260 {
                j += 1;
            }
            if j > i + 4 {
                if let Ok(s) = std::str::from_utf8(&bytes[i..j]) {
                    paths.push(PathBuf::from(s.trim()));
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }

    // UTF-16LE `X:\...`
    let mut i = 0usize;
    while i + 8 < bytes.len() {
        if bytes[i].is_ascii_alphabetic()
            && bytes[i + 1] == 0
            && bytes[i + 2] == b':'
            && bytes[i + 3] == 0
            && bytes[i + 4] == b'\\'
            && bytes[i + 5] == 0
        {
            let mut units = vec![bytes[i] as u16, b':' as u16, b'\\' as u16];
            let mut j = i + 6;
            while j + 1 < bytes.len() && units.len() < 260 {
                let u = u16::from_le_bytes([bytes[j], bytes[j + 1]]);
                if u < 0x20 || (u < 0x80 && !is_valid_char(u as u8)) {
                    break;
                }
                units.push(u);
                j += 2;
            }
            if units.len() > 4 {
                let s = String::from_utf16_lossy(&units);
                paths.push(PathBuf::from(s.trim()));
            }
            i = j;
        } else {
            i += 1;
        }
    }
    paths
}

fn scan_lnk_dir(
    dir: &Path,
    depth: u8,
    seen_roots: &mut HashSet<String>,
    found: &mut Vec<PortTarget>,
) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_dir() && !is_reparse_point(&p) && depth < 2 {
            scan_lnk_dir(&p, depth + 1, seen_roots, found);
        } else if p.is_file()
            && p.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk"))
            && p.metadata().is_ok_and(|m| m.len() <= 64 * 1024)
        {
            if let Ok(bytes) = fs::read(&p) {
                for cand in extract_lnk_drive_paths(&bytes) {
                    try_register_selection(&cand, seen_roots, found);
                }
            }
        }
    }
}

fn scan_official_configs_and_shortcuts(seen_roots: &mut HashSet<String>, found: &mut Vec<PortTarget>) {
    let mut json_paths = Vec::new();
    if let Ok(app) = std::env::var("APPDATA") {
        let app_dir = PathBuf::from(&app);
        json_paths.push(app_dir.join("app.skuza.vodka").join("launcher-config.json"));
        json_paths.push(app_dir.join("app.vglalala.vodka-rdna").join("launcher-config.json"));
        json_paths.push(app_dir.join("com.bybogdy.victory.launcher").join("config.json"));
        scan_lnk_dir(
            &app_dir.join("Microsoft\\Windows\\Start Menu\\Programs"),
            0,
            seen_roots,
            found,
        );
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        let local_dir = PathBuf::from(&local);
        json_paths.push(local_dir.join("app.skuza.vodka").join("launcher-config.json"));
        json_paths.push(local_dir.join("VIctoryBogdy").join("appdata").join("launcher").join("config.json"));
        json_paths.push(local_dir.join("com.bybogdy.victory.launcher").join("config.json"));
    }
    let user_data_rdna = PathBuf::from(r"F:\UserData\vodka-rdna-launcher\launcher-config.json");
    if user_data_rdna.is_file() {
        json_paths.push(user_data_rdna);
    }

    for jp in json_paths {
        if let Ok(txt) = fs::read_to_string(&jp) {
            if let Some(exe) = extract_json_string(&txt, "larpExe") {
                try_register_selection(Path::new(&exe), seen_roots, found);
            }
            if let Some(dir) = extract_json_string(&txt, "install_dir") {
                try_register_selection(Path::new(&dir), seen_roots, found);
            }
        }
    }

    if let Ok(prof) = std::env::var("USERPROFILE") {
        scan_lnk_dir(&PathBuf::from(prof).join("Desktop"), 0, seen_roots, found);
    }
    if let Ok(pub_dir) = std::env::var("PUBLIC") {
        scan_lnk_dir(&PathBuf::from(pub_dir).join("Desktop"), 0, seen_roots, found);
    }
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
        let key = path_key(&target.root_dir);
        if seen_roots.insert(key) {
            // Follow VIctory-Bogdy's `install_dir` if the launcher points to another directory.
            if target.variant == PortVariant::VictoryBogdy {
                if let Ok(cfg) = fs::read_to_string(target.root_dir.join("appdata").join("launcher").join("config.json")) {
                    if let Some(inst) = extract_json_string(&cfg, "install_dir") {
                        try_register_selection(Path::new(&inst), seen_roots, found);
                    }
                }
            }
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
    scan_official_configs_and_shortcuts(seen_roots, found);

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

fn expected_process_names(target: &PortTarget) -> Vec<String> {
    let mut names = vec!["game_scarlett_master.exe".to_string()];
    if let Some(exe_name) = target.port_exe.file_name().and_then(|n| n.to_str()) {
        names.push(exe_name.to_ascii_lowercase());
    }
    match target.variant {
        PortVariant::Vodka | PortVariant::VodkaRdna => {
            for extra in [
                "vodka.exe",
                "vodka-znver5.exe",
                "vodka-launcher.exe",
                "vodka-continued.exe",
                "vodka-continued-launcher.exe",
            ] {
                if !names.iter().any(|n| n == extra) {
                    names.push(extra.to_string());
                }
            }
        }
        PortVariant::VictoryBogdy => {
            for extra in ["victory-amd.exe", "victory.exe", "victory-bogdy-launcher.exe"] {
                if !names.iter().any(|n| n == extra) {
                    names.push(extra.to_string());
                }
            }
        }
        PortVariant::Aura => {
            for extra in ["aura.exe", "aura launcher.exe"] {
                if !names.iter().any(|n| n == extra) {
                    names.push(extra.to_string());
                }
            }
        }
        _ => {}
    }
    names
}

pub fn find_running_port_processes(target: &PortTarget) -> Vec<String> {
    let wanted = expected_process_names(target);
    let mut active = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE || snap == 0 {
            return active;
        }
        let mut pe: ProcessEntry32W = std::mem::zeroed();
        pe.dw_size = std::mem::size_of::<ProcessEntry32W>() as u32;
        if Process32FirstW(snap, &mut pe) != 0 {
            loop {
                let end = pe.sz_exe_file.iter().position(|&c| c == 0).unwrap_or(pe.sz_exe_file.len());
                let exe = String::from_utf16_lossy(&pe.sz_exe_file[..end]);
                let low = exe.to_ascii_lowercase();
                if wanted.iter().any(|w| w == &low) && !active.iter().any(|a: &String| a.eq_ignore_ascii_case(&exe)) {
                    active.push(exe);
                }
                pe.sz_exe_file = [0; 260];
                if Process32NextW(snap, &mut pe) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    active
}

fn ensure_port_not_running(target: &PortTarget) -> Result<(), String> {
    let running = find_running_port_processes(target);
    if running.is_empty() {
        return Ok(());
    }
    Err(format!(
        "Jocul sau launcherul ruleaza in acest moment ({}).\r\n\
         Inchide-le complet din taskbar / Task Manager si apoi reincearca!",
        running.join(", ")
    ))
}

fn is_gta6_ro_dll_bytes(bytes: &[u8]) -> bool {
    const MARKERS: [&[u8]; 3] = [b"gta6-ro", b"gta6-tr-yama", b"tr_yama.ini"];
    MARKERS
        .iter()
        .any(|m| bytes.windows(m.len()).any(|w| w == *m))
}

/// Cleans up old proxy `winmm.dll` / root `tr_yama` duplicates only when verified to belong to `gta6-ro`.
fn cleanup_legacy_mod_files(target: &PortTarget, ini_preserved: &mut bool) -> Result<bool, String> {
    if target.dll_name != "gta6_ro.dll" {
        return Ok(false);
    }
    let mut cleaned = false;

    for candidate in [
        target.root_dir.join("winmm.dll"),
        target.dll_dir.join("winmm.dll"),
        target.root_dir.join("engine").join("winmm.dll"),
        target.root_dir.join("bin").join("winmm.dll"),
    ] {
        if candidate.is_file() {
            if let Ok(bytes) = fs::read(&candidate) {
                if is_gta6_ro_dll_bytes(&bytes) {
                    fs::remove_file(&candidate).map_err(|e| {
                        format!(
                            "Nu pot sterge vechiul {} pentru migrarea la {}: {e}",
                            candidate.display(),
                            target.dll_name
                        )
                    })?;
                    cleaned = true;
                }
            }
        }
    }

    let legacy_tr = target.root_dir.join("tr_yama");
    if legacy_tr.is_dir() && path_key(&legacy_tr) != path_key(&target.tr_dir) && !is_reparse_point(&legacy_tr) {
        let old_ini = legacy_tr.join("tr_yama.ini");
        let new_ini = target.tr_dir.join("tr_yama.ini");
        if old_ini.is_file() && !*ini_preserved {
            if let Ok(data) = fs::read(&old_ini) {
                if fs::write(&new_ini, data).is_ok() {
                    *ini_preserved = true;
                }
            }
        }
        for cat in &TSV_CATEGORIES {
            let p = legacy_tr.join(cat.filename);
            if p.is_file() && fs::remove_file(&p).is_ok() {
                cleaned = true;
            }
        }
        for meta in ["tr_yama.ini", "tr_yama.log"] {
            let p = legacy_tr.join(meta);
            if p.is_file() && fs::remove_file(&p).is_ok() {
                cleaned = true;
            }
        }
        if fs::read_dir(&legacy_tr).is_ok_and(|mut it| it.next().is_none()) {
            let _ = fs::remove_dir(&legacy_tr);
        }
    }

    Ok(cleaned)
}

fn post_install_message(target: &PortTarget) -> String {
    if target.variant == PortVariant::VictoryBogdy {
        if target.dll_name == "gta6_ro.dll" {
            return "Porneste jocul normal (VIctory-Bogdy-Launcher.exe / PLAY.cmd / JUGAR.cmd / victory-amd.exe). Modul este activ nativ in mods\\gta6_ro.dll.".to_string();
        }
        return "Porneste jocul normal (victory-amd.exe / victory.exe). Traducerea este activa automat.".to_string();
    }
    target.variant.post_install_note().to_string()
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

    ensure_port_not_running(target)?;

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

    on_progress(88, "Curatare versiuni vechi / duplicate...");
    let migrated_legacy = cleanup_legacy_mod_files(target, &mut ini_preserved)?;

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
        migrated_legacy,
        defender_blocked,
        note: post_install_message(target),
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

    // 6. Port-specific launcher checks & duplicate protection
    let running = find_running_port_processes(target);
    if !running.is_empty() {
        has_warn = true;
        lines.push(format!(
            "[ATENTIE] Proces(e) pornite acum: {} (inchide jocul inainte de actualizare/dezinstalare).",
            running.join(", ")
        ));
    }

    if target.dll_name == "gta6_ro.dll" {
        for old_winmm in [
            target.root_dir.join("winmm.dll"),
            target.root_dir.join("engine").join("winmm.dll"),
            target.root_dir.join("bin").join("winmm.dll"),
        ] {
            if old_winmm.is_file() && fs::read(&old_winmm).is_ok_and(|b| is_gta6_ro_dll_bytes(&b)) {
                has_warn = true;
                lines.push(format!(
                    "[ATENTIE] Gasit vechi {} langa modul din mods\\. Apasa INSTALEAZA / ACTUALIZEAZA pentru curatare automata!",
                    old_winmm.display()
                ));
            }
        }
    }

    if target.variant == PortVariant::Aura {
        let play_log = target.root_dir.join("logs").join("play.log");
        if let Ok(txt) = fs::read_to_string(&play_log) {
            if txt.contains("gta6_ro") {
                lines.push("[OK] AURA logs\\play.log confirma incarcarea mods\\gta6_ro.dll.".to_string());
            }
        }
    } else if matches!(target.variant, PortVariant::Vodka | PortVariant::VodkaRdna) {
        for (cfg_path, cfg) in vodka_matching_configs(&target.root_dir) {
            if extract_json_bool(&cfg, "disableNativeMods") == Some(true) {
                has_error = true;
                lines.push(format!(
                    "[EROARE] In {} este setat disableNativeMods = true! Activeaza native mods din VODKA Launcher.",
                    cfg_path.display()
                ));
            }
            if let Some(custom) = extract_json_string(&cfg, "modsDir") {
                if !custom.trim().is_empty() {
                    lines.push(format!("[OK] VODKA modsDir detectat: {}", custom.trim()));
                }
            }
        }
        let vodka_log = target.root_dir.join("logs").join("launcher.log");
        if let Ok(txt) = fs::read_to_string(&vodka_log) {
            if txt.contains("Mod gta6_ro loaded") {
                lines.push("[OK] VODKA launcher.log confirma incarcarea mods\\gta6_ro.dll.".to_string());
            }
        }
    } else if target.variant == PortVariant::VictoryBogdy {
        let runtime_logs = target.root_dir.join("appdata").join("amd-preload-v1").join("logs");
        if let Ok(entries) = fs::read_dir(&runtime_logs) {
            let latest = entries
                .flatten()
                .map(|e| e.path())
                .filter(|p| p.extension().is_some_and(|e| e == "log"))
                .max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok());
            if let Some(log_p) = latest {
                if let Ok(txt) = fs::read_to_string(&log_p) {
                    if txt.contains("bogdy::mods") && txt.contains("gta6_ro") {
                        lines.push("[OK] Victory-Bogdy runtime.log confirma incarcarea mods\\gta6_ro.dll.".to_string());
                    }
                }
            }
        }
    }
    lines.push(format!("[SFAT PORT] {}", post_install_message(target)));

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
    ensure_port_not_running(target)?;
    let mut actions = Vec::new();
    let dll = target.dll_path();
    if dll.is_file() {
        fs::remove_file(&dll)
            .map_err(|e| format!("Nu pot sterge {}. Inchide jocul mai intai! ({e})", dll.display()))?;
        actions.push(format!("Sters DLL: {}", dll.display()));
    }
    if target.dll_name == "gta6_ro.dll" {
        let old_winmm = target.root_dir.join("winmm.dll");
        if old_winmm.is_file() && fs::read(&old_winmm).is_ok_and(|b| is_gta6_ro_dll_bytes(&b)) {
            if fs::remove_file(&old_winmm).is_ok() {
                actions.push(format!("Sters DLL vechi: {}", old_winmm.display()));
            }
        }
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

    #[test]
    fn victory_bogdy_with_mods_migrates_old_winmm_and_preserves_third_party_winmm() {
        let d = temp_dir("vb_mods");
        fs::write(d.join("victory-amd.exe"), b"mz").unwrap();
        fs::create_dir_all(d.join("mods")).unwrap();
        fs::create_dir_all(d.join("tr_yama")).unwrap();
        fs::write(d.join("tr_yama").join("tr_yama.ini"), b"enabled = true\nsafe_font = false\n").unwrap();
        fs::write(d.join("tr_yama").join("01_ui_prompts.tsv"), b"old\told\n").unwrap();
        // Old gta6-ro winmm.dll in root should be cleaned during migration
        fs::write(d.join("winmm.dll"), b"MZ...[gta6-ro] active...").unwrap();

        let target = resolve_port_dir(&d).unwrap();
        assert_eq!(target.variant, PortVariant::VictoryBogdy);
        assert_eq!(target.dll_name, "gta6_ro.dll");
        assert_eq!(target.dll_path(), d.join("mods").join("gta6_ro.dll"));

        let blob = pack_entries(&[
            ("winmm.dll", b"new_gta6_ro_dll"),
            ("tr_yama/06_story_subtitles.tsv", b"a\tb\n"),
            ("tr_yama/tr_yama.ini", b"enabled = true\nsafe_font = true\n"),
        ]);
        let entries = crate::archive_fmt::unpack_entries(&blob).unwrap();
        let rep = install_to_port_selective(&target, &entries, &["06_story_subtitles.tsv"], |_, _| {}).unwrap();
        assert!(rep.migrated_legacy);
        assert!(rep.ini_preserved);
        assert!(!d.join("winmm.dll").exists());
        assert!(!d.join("tr_yama").exists());
        assert!(d.join("mods").join("gta6_ro.dll").is_file());
        let migrated_ini = fs::read_to_string(d.join("mods").join("tr_yama").join("tr_yama.ini")).unwrap();
        assert!(migrated_ini.contains("safe_font = false"));

        // Unrelated third-party winmm.dll must never be deleted
        fs::write(d.join("winmm.dll"), b"MZ...unrelated_third_party_wrapper...").unwrap();
        let rep2 = install_to_port_selective(&target, &entries, &["06_story_subtitles.tsv"], |_, _| {}).unwrap();
        assert!(!rep2.migrated_legacy);
        assert!(d.join("winmm.dll").is_file());

        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn vodka_respects_custom_mods_dir_and_extracts_json_and_lnk_paths() {
        let d = temp_dir("vodka_custom");
        let custom_mods = temp_dir("vodka_custom_mods");
        fs::write(d.join("vodka.exe"), b"mz").unwrap();
        fs::write(d.join("GTA6-VODKA-RDNA-PC.exe"), b"mz").unwrap();
        let cfg = format!(
            "{{\"paths\":{{\"larpExe\":\"{}\",\"modsDir\":\"{}\"}},\"launch\":{{\"disableNativeMods\":false}}}}",
            d.join("vodka.exe").to_string_lossy().replace('\\', "\\\\"),
            custom_mods.to_string_lossy().replace('\\', "\\\\")
        );
        fs::write(d.join("launcher-config.json"), cfg).unwrap();

        let target = resolve_port_dir(&d).unwrap();
        assert_eq!(target.variant, PortVariant::VodkaRdna);
        assert_eq!(target.dll_path(), custom_mods.join("gta6_ro.dll"));
        assert_eq!(target.tr_dir, custom_mods.join("tr_yama"));

        // Simulated UTF-16LE + ASCII shortcut payload
        let mut lnk_bytes = b"L\0\0\0...C:\\Games\\VODKA\\vodka.exe\0...".to_vec();
        let wide_p: Vec<u8> = "D:\\Games\\victory-bogdy\\PLAY.cmd\0"
            .encode_utf16()
            .flat_map(|u| u.to_le_bytes())
            .collect();
        lnk_bytes.extend_from_slice(&wide_p);
        let parsed = extract_lnk_drive_paths(&lnk_bytes);
        assert!(parsed.contains(&PathBuf::from(r"C:\Games\VODKA\vodka.exe")));
        assert!(parsed.contains(&PathBuf::from(r"D:\Games\victory-bogdy\PLAY.cmd")));

        let _ = fs::remove_dir_all(&d);
        let _ = fs::remove_dir_all(&custom_mods);
    }

    #[test]
    fn resolves_aura_v116_and_legacy_v10x_and_installs_into_mods() {
        let d = temp_dir("aura_v116");
        fs::create_dir_all(d.join("engine")).unwrap();
        fs::create_dir_all(d.join("bin")).unwrap();
        fs::write(d.join("Aura Launcher.exe"), b"mz").unwrap();
        fs::write(d.join("aura.cmd"), b"@echo off\n").unwrap();
        fs::write(d.join("bin").join("launch-aura.ps1"), b"# aura").unwrap();
        let engine_exe = d.join("engine").join("aura.exe");
        fs::write(&engine_exe, b"mz").unwrap();

        let target = resolve_user_selection(&engine_exe).unwrap();
        assert_eq!(target.variant, PortVariant::Aura);
        assert_eq!(target.root_dir, d);
        assert_eq!(target.dll_name, "gta6_ro.dll");
        assert_eq!(target.dll_path(), d.join("mods").join("gta6_ro.dll"));
        assert_eq!(target.tr_dir, d.join("mods").join("tr_yama"));

        // Install only story subtitles + missions and verify cleanup of stray engine\winmm.dll
        fs::write(d.join("engine").join("winmm.dll"), b"MZ...[gta6-ro] active...").unwrap();
        let blob = pack_entries(&[
            ("winmm.dll", b"aura_ro_dll"),
            ("tr_yama/06_story_subtitles.tsv", b"a\tb\n"),
            ("tr_yama/04_missions_gameplay.tsv", b"c\td\n"),
            ("tr_yama/tr_yama.ini", b"enabled = true\n"),
        ]);
        let entries = crate::archive_fmt::unpack_entries(&blob).unwrap();
        let rep = install_to_port_selective(
            &target,
            &entries,
            &["06_story_subtitles.tsv", "04_missions_gameplay.tsv"],
            |_, _| {},
        )
        .unwrap();
        assert!(rep.migrated_legacy);
        assert_eq!(rep.tsv_written, 2);
        assert!(!d.join("engine").join("winmm.dll").exists());
        assert!(d.join("mods").join("gta6_ro.dll").is_file());

        fs::write(
            target.log_path(),
            "[gta6-ro] hook installed\n[gta6-ro] first Romanian translation served\n",
        )
        .unwrap();
        let diag = diagnose_port(&target, Some(sha256(b"aura_ro_dll")));
        assert_eq!(diag.overall, CheckLevel::Ok);

        uninstall_from_port(&target).unwrap();
        assert!(!target.dll_path().exists());
        assert!(!target.tr_dir.exists());
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn resolves_vodka_continued_and_installs_into_mods() {
        let d = temp_dir("vodka_continued");
        fs::write(d.join("vodka-continued.exe"), b"mz").unwrap();
        fs::write(d.join("vodka-continued-launcher.exe"), b"mz").unwrap();

        let target = resolve_port_dir(&d).unwrap();
        assert_eq!(target.variant, PortVariant::Vodka);
        assert_eq!(target.dll_path(), d.join("mods").join("gta6_ro.dll"));
        assert_eq!(target.tr_dir, d.join("mods").join("tr_yama"));
        let _ = fs::remove_dir_all(&d);
    }
}
