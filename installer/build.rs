use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[path = "src/archive_fmt.rs"]
mod archive_fmt;

fn locate_dll(repo_root: &Path, profile: &str) -> PathBuf {
    if let Ok(custom) = env::var("GTA6_RO_DLL") {
        let p = PathBuf::from(custom);
        if p.is_file() {
            return p;
        }
    }
    let rel = repo_root.join("target").join("release").join("winmm.dll");
    if rel.is_file() {
        return rel;
    }
    if profile != "release" {
        let dbg = repo_root.join("target").join("debug").join("winmm.dll");
        if dbg.is_file() {
            println!("cargo:warning=Folosesc target/debug/winmm.dll pentru build-ul debug de installer.");
            return dbg;
        }
    }
    panic!(
        "Nu am gasit target/release/winmm.dll. Ruleaza mai intai 'cargo build --release -p gta6-ro'."
    );
}

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let repo_root = manifest_dir.parent().expect("installer must sit in repo root");
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let profile = env::var("PROFILE").unwrap_or_else(|_| "debug".to_string());

    println!("cargo:rerun-if-env-changed=GTA6_RO_DLL");
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=src/archive_fmt.rs");

    let dll_path = locate_dll(repo_root, &profile);
    println!("cargo:rerun-if-changed={}", dll_path.display());

    let tr_dir = repo_root.join("tr_yama");
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    files.push((
        "winmm.dll".to_string(),
        fs::read(&dll_path).expect("failed reading winmm.dll"),
    ));

    let mut tr_entries: Vec<PathBuf> = fs::read_dir(&tr_dir)
        .expect("failed reading tr_yama")
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            p.is_file()
                && ((name.len() > 4
                    && name.as_bytes()[0].is_ascii_digit()
                    && name.as_bytes()[1].is_ascii_digit()
                    && name.ends_with(".tsv"))
                    || name.eq_ignore_ascii_case("tr_yama.ini"))
        })
        .collect();
    tr_entries.sort();

    assert!(
        tr_entries.iter().filter(|p| p.extension().is_some_and(|e| e == "tsv")).count() == 7,
        "Expected all 7 numbered TSV files in {}",
        tr_dir.display()
    );

    for path in tr_entries {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let data = fs::read(&path).expect("failed reading tr_yama file");
        files.push((format!("tr_yama/{name}"), data));
    }

    let refs: Vec<(&str, &[u8])> = files.iter().map(|(p, d)| (p.as_str(), d.as_slice())).collect();
    let blob = archive_fmt::pack_entries(&refs);
    let payload_path = out_dir.join("payload.bin");
    fs::write(&payload_path, &blob).expect("failed writing payload.bin");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let manifest_path = manifest_dir.join("app.manifest");
        println!("cargo:rustc-link-arg-bins=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg-bins=/MANIFESTINPUT:{}",
            manifest_path.display()
        );

        // Embed standard Windows VS_VERSION_INFO metadata so the installer carries valid PE descriptors.
        let rc_path = out_dir.join("version.rc");
        let res_path = out_dir.join("version.res");
        let ver = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "1.33.0".to_string());
        let mut nums = ver.split('.').map(|s| s.parse::<u16>().unwrap_or(0));
        let (maj, min, pat) = (
            nums.next().unwrap_or(1),
            nums.next().unwrap_or(33),
            nums.next().unwrap_or(0),
        );
        let rc_content = format!(
            "1 VERSIONINFO\r\n\
             FILEVERSION {maj},{min},{pat},0\r\n\
             PRODUCTVERSION {maj},{min},{pat},0\r\n\
             FILEFLAGSMASK 0x3fL\r\n\
             FILEFLAGS 0x0L\r\n\
             FILEOS 0x40004L\r\n\
             FILETYPE 0x1L\r\n\
             FILESUBTYPE 0x0L\r\n\
             BEGIN\r\n\
               BLOCK \"StringFileInfo\"\r\n\
               BEGIN\r\n\
                 BLOCK \"040904B0\"\r\n\
                 BEGIN\r\n\
                   VALUE \"CompanyName\", \"Ciprian Simion (GTA6-RO)\\0\"\r\n\
                   VALUE \"FileDescription\", \"GTA6-RO Offline Romanian Localization Installer\\0\"\r\n\
                   VALUE \"FileVersion\", \"{maj}.{min}.{pat}.0\\0\"\r\n\
                   VALUE \"InternalName\", \"GTA6-RO-Setup\\0\"\r\n\
                   VALUE \"LegalCopyright\", \"MIT License - Ciprian Simion\\0\"\r\n\
                   VALUE \"OriginalFilename\", \"GTA6-RO-Setup.exe\\0\"\r\n\
                   VALUE \"ProductName\", \"GTA6-RO Offline Romanian Localization\\0\"\r\n\
                   VALUE \"ProductVersion\", \"{ver}\\0\"\r\n\
                 END\r\n\
               END\r\n\
               BLOCK \"VarFileInfo\"\r\n\
               BEGIN\r\n\
                 VALUE \"Translation\", 0x0409, 1200\r\n\
               END\r\n\
             END\r\n"
        );
        fs::write(&rc_path, rc_content).expect("failed writing installer version.rc");

        if let Some(rc_exe) = find_rc_exe() {
            let status = std::process::Command::new(&rc_exe)
                .args(["/nologo", "/fo"])
                .arg(&res_path)
                .arg(&rc_path)
                .status()
                .expect("failed launching rc.exe");
            assert!(status.success(), "rc.exe failed compiling installer version.rc");
            println!("cargo:rustc-link-arg-bins={}", res_path.display());
        } else {
            println!("cargo:warning=rc.exe not found; GTA6-RO-Setup.exe will be built without VS_VERSION_INFO");
        }
    }
}

fn find_rc_exe() -> Option<PathBuf> {
    if std::process::Command::new("rc.exe")
        .arg("/?")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok()
    {
        return Some(PathBuf::from("rc.exe"));
    }
    let kits = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = fs::read_dir(&kits) {
        let mut versions: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|x| x.path())).collect();
        versions.sort();
        for dir in versions.into_iter().rev() {
            let candidate = dir.join("x64").join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}
