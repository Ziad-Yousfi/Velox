use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/velox.rc");
    println!("cargo:rerun-if-changed=assets/velox.ico");

    // Embed the Velox icon as the Windows executable icon (MinGW toolchain).
    let windres = "C:/Users/yousf/AppData/Local/Temp/velox-tc/mingw64/bin/windres.exe";
    if !std::path::Path::new(windres).exists() {
        return;
    }
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap_or_default());
    let obj = out_dir.join("velox_icon.o");
    let status = Command::new(windres)
        .args(["-i", "assets/velox.rc", "-O", "coff", "-o"])
        .arg(&obj)
        .status();
    if let Ok(s) = status {
        if s.success() {
            println!("cargo:rustc-link-arg={}", obj.display());
        }
    }
}
