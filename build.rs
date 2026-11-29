fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    println!("cargo:rerun-if-changed=assets/navitune.manifest");
    println!("cargo:rerun-if-changed=assets/navitune.rc");

    // Only embed the UAC requireAdministrator manifest on release builds so `cargo test`
    // can execute unit-test binaries in standard non-elevated shells without OS error 740.
    if std::env::var("PROFILE").as_deref() != Ok("release") {
        return;
    }

    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let target_env = std::env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    if target_env == "gnu" {
        let res_obj = out_dir.join("navitune_manifest.o");
        let status = std::process::Command::new("windres")
            .args(["assets/navitune.rc", "-O", "coff", "-o"])
            .arg(&res_obj)
            .status();
        if let Ok(st) = status {
            if st.success() {
                // Override MinGW's default-manifest.o via a static archive in OUT_DIR
                // to avoid `.rsrc merge failure: multiple non-default manifests`.
                let default_manifest_a = out_dir.join("libdefault-manifest.a");
                let ar_ok = std::process::Command::new("ar")
                    .args(["rcs"])
                    .arg(&default_manifest_a)
                    .arg(&res_obj)
                    .status()
                    .map(|s| s.success())
                    .unwrap_or(false);
                if ar_ok {
                    println!("cargo:rustc-link-search=native={}", out_dir.display());
                } else {
                    println!("cargo:rustc-link-arg-bin=navitune={}", res_obj.display());
                }
            }
        }
    } else {
        let res_lib = out_dir.join("navitune_manifest.res");
        let status = std::process::Command::new("rc.exe")
            .args(["/nologo", "/fo"])
            .arg(&res_lib)
            .arg("assets/navitune.rc")
            .status();
        if let Ok(st) = status {
            if st.success() {
                println!("cargo:rustc-link-arg-bin=navitune={}", res_lib.display());
            }
        }
    }
}
