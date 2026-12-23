use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=winmm_exports.txt");
    println!("cargo:rerun-if-changed=build.rs");

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let raw = fs::read_to_string(manifest_dir.join("winmm_exports.txt"))
        .expect("winmm_exports.txt missing");

    let mut exports: Vec<(u32, String)> = Vec::new();
    for line in raw.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.split_whitespace();
        let ord: u32 = parts.next().unwrap().parse().expect("invalid ordinal");
        let name = parts.next().unwrap().to_owned();
        exports.push((ord, name));
    }

    // 1) Generate winmm.def exporting all 180 standard Windows x64 winmm.dll symbols.
    let def_path = out_dir.join("winmm.def");
    {
        let mut f = fs::File::create(&def_path).unwrap();
        writeln!(f, "LIBRARY winmm").unwrap();
        writeln!(f, "EXPORTS").unwrap();
        for (idx, (ord, name)) in exports.iter().enumerate() {
            writeln!(f, "    {name}=__winmm_thunk_{idx} @{ord}").unwrap();
        }
    }

    // 2) Generate Rust file with the export name table + x64 lazy-forwarding thunks.
    let gen_path = out_dir.join("winmm_proxy_gen.rs");
    {
        let mut f = fs::File::create(&gen_path).unwrap();
        writeln!(f, "pub const WINMM_EXPORT_COUNT: usize = {};", exports.len()).unwrap();
        writeln!(f, "pub static WINMM_EXPORT_NAMES: [&[u8]; WINMM_EXPORT_COUNT] = [").unwrap();
        for (_, name) in &exports {
            writeln!(f, "    b\"{name}\\0\",").unwrap();
        }
        writeln!(f, "];").unwrap();

        writeln!(
            f,
            "#[unsafe(no_mangle)]\npub static mut WINMM_PROCS: [usize; WINMM_EXPORT_COUNT] = [0; WINMM_EXPORT_COUNT];"
        )
        .unwrap();

        writeln!(f, "#[cfg(all(windows, target_arch = \"x86_64\"))]").unwrap();
        writeln!(f, "core::arch::global_asm!(").unwrap();
        writeln!(f, "    \".text\",").unwrap();
        for idx in 0..exports.len() {
            let offset = idx * 8;
            writeln!(f, "    \".globl __winmm_thunk_{idx}\",").unwrap();
            writeln!(f, "    \"__winmm_thunk_{idx}:\",").unwrap();
            writeln!(f, "    \"    lea rax, [rip + WINMM_PROCS]\",").unwrap();
            writeln!(f, "    \"    mov rax, qword ptr [rax + {offset}]\",").unwrap();
            writeln!(f, "    \"    test rax, rax\",").unwrap();
            writeln!(f, "    \"    jz 1f\",").unwrap();
            writeln!(f, "    \"    jmp rax\",").unwrap();
            writeln!(f, "    \"1:\",").unwrap();
            writeln!(f, "    \"    push rcx\",").unwrap();
            writeln!(f, "    \"    push rdx\",").unwrap();
            writeln!(f, "    \"    push r8\",").unwrap();
            writeln!(f, "    \"    push r9\",").unwrap();
            writeln!(f, "    \"    sub rsp, 0x28\",").unwrap();
            writeln!(f, "    \"    call winmm_ensure_loaded\",").unwrap();
            writeln!(f, "    \"    add rsp, 0x28\",").unwrap();
            writeln!(f, "    \"    pop r9\",").unwrap();
            writeln!(f, "    \"    pop r8\",").unwrap();
            writeln!(f, "    \"    pop rdx\",").unwrap();
            writeln!(f, "    \"    pop rcx\",").unwrap();
            writeln!(f, "    \"    lea rax, [rip + WINMM_PROCS]\",").unwrap();
            writeln!(f, "    \"    mov rax, qword ptr [rax + {offset}]\",").unwrap();
            writeln!(f, "    \"    test rax, rax\",").unwrap();
            writeln!(f, "    \"    jz 2f\",").unwrap();
            writeln!(f, "    \"    jmp rax\",").unwrap();
            writeln!(f, "    \"2:\",").unwrap();
            writeln!(f, "    \"    xor eax, eax\",").unwrap();
            writeln!(f, "    \"    ret\",").unwrap();
        }
        writeln!(f, ");").unwrap();
    }

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rustc-cdylib-link-arg=/DEF:{}", def_path.display());

        // Embed standard Windows VS_VERSION_INFO metadata so the DLL carries valid PE descriptors.
        let rc_path = out_dir.join("version.rc");
        let res_path = out_dir.join("version.res");
        let ver = env::var("CARGO_PKG_VERSION").unwrap_or_else(|_| "1.32.0".to_string());
        let mut nums = ver.split('.').map(|s| s.parse::<u16>().unwrap_or(0));
        let (maj, min, pat) = (
            nums.next().unwrap_or(1),
            nums.next().unwrap_or(32),
            nums.next().unwrap_or(0),
        );
        let rc_content = format!(
            "1 VERSIONINFO\r\n\
             FILEVERSION {maj},{min},{pat},0\r\n\
             PRODUCTVERSION {maj},{min},{pat},0\r\n\
             FILEFLAGSMASK 0x3fL\r\n\
             FILEFLAGS 0x0L\r\n\
             FILEOS 0x40004L\r\n\
             FILETYPE 0x2L\r\n\
             FILESUBTYPE 0x0L\r\n\
             BEGIN\r\n\
               BLOCK \"StringFileInfo\"\r\n\
               BEGIN\r\n\
                 BLOCK \"040904B0\"\r\n\
                 BEGIN\r\n\
                   VALUE \"CompanyName\", \"Ciprian Simion (GTA6-RO)\\0\"\r\n\
                   VALUE \"FileDescription\", \"GTA6-RO Offline Romanian Localization Module\\0\"\r\n\
                   VALUE \"FileVersion\", \"{maj}.{min}.{pat}.0\\0\"\r\n\
                   VALUE \"InternalName\", \"gta6_ro\\0\"\r\n\
                   VALUE \"LegalCopyright\", \"MIT License - Ciprian Simion / emretascii\\0\"\r\n\
                   VALUE \"OriginalFilename\", \"winmm.dll\\0\"\r\n\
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
        fs::write(&rc_path, rc_content).expect("failed writing version.rc");

        if let Some(rc_exe) = find_rc_exe() {
            let status = std::process::Command::new(&rc_exe)
                .args(["/nologo", "/fo"])
                .arg(&res_path)
                .arg(&rc_path)
                .status()
                .expect("failed launching rc.exe");
            assert!(status.success(), "rc.exe failed compiling version.rc");
            println!("cargo:rustc-cdylib-link-arg={}", res_path.display());
        } else {
            println!("cargo:warning=rc.exe not found; winmm.dll will be built without VS_VERSION_INFO");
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
