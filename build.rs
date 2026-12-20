use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/velox.rc");
    println!("cargo:rerun-if-changed=assets/velox.ico");
    println!("cargo:rerun-if-env-changed=VELOX_WINDRES");

    // The icon resource is only used by Windows executables.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap_or_default());

    // GNU toolchain: windres builds a COFF object that the linker accepts.
    let windres_candidates = [
        std::env::var("VELOX_WINDRES").unwrap_or_default(),
        "C:/Users/yousf/AppData/Local/Temp/velox-tc/mingw64/bin/windres.exe".to_string(),
        "windres".to_string(),
        "x86_64-w64-mingw32-windres".to_string(),
    ];
    for candidate in windres_candidates.iter().filter(|c| !c.is_empty()) {
        let obj = out_dir.join("velox_icon.o");
        let _ = std::fs::remove_file(&obj);
        let status = Command::new(candidate)
            .args(["-i", "assets/velox.rc", "-O", "coff", "-o"])
            .arg(&obj)
            .status();
        if matches!(status, Ok(s) if s.success()) && obj.exists() {
            println!("cargo:rustc-link-arg={}", obj.display());
            return;
        }
    }

    // MSVC toolchain: rc.exe builds a .res file that link.exe accepts.
    let res = out_dir.join("velox_icon.res");
    let _ = std::fs::remove_file(&res);
    for rc in rc_candidates() {
        let status = Command::new(&rc)
            .current_dir("assets")
            .args(["/nologo", "/fo"])
            .arg(&res)
            .arg("velox.rc")
            .status();
        if matches!(status, Ok(s) if s.success()) && res.exists() {
            println!("cargo:rustc-link-arg={}", res.display());
            return;
        }
    }
}

/// Finds rc.exe: PATH first, then the newest MSVC toolchain from vswhere.
fn rc_candidates() -> Vec<PathBuf> {
    let mut out = vec![PathBuf::from("rc.exe")];
    let vswhere = PathBuf::from(r"C:\Program Files (x86)\Microsoft Visual Studio\Installer\vswhere.exe");
    if !vswhere.exists() {
        return out;
    }
    let query = Command::new(&vswhere)
        .args(["-latest", "-products", "*", "-property", "installationPath"])
        .output();
    let Ok(query) = query else { return out };
    let install = String::from_utf8_lossy(&query.stdout).trim().to_string();
    if install.is_empty() {
        return out;
    }
    let tools = PathBuf::from(&install).join("VC").join("Tools").join("MSVC");
    let Ok(entries) = std::fs::read_dir(&tools) else { return out };
    let mut versions: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    versions.sort();
    for v in versions.into_iter().rev() {
        for arch in ["Hostx64", "Hostx86"] {
            for target in ["x64", "x86"] {
                let rc = v.join("bin").join(arch).join(target).join("rc.exe");
                if rc.exists() {
                    out.push(rc);
                }
            }
        }
    }
    out
}
