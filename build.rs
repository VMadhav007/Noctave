fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/noctave.ico");
        println!("cargo:rerun-if-changed=packaging/icon.rc");
        let object = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("icon.o");
        let status = std::process::Command::new("windres")
            .args(["packaging/icon.rc", "-O", "coff", "-o"])
            .arg(&object)
            .status()
            .expect("Windows builds require GNU windres");
        assert!(status.success(), "Failed to compile Noctave icon");
        println!("cargo:rustc-link-arg={}", object.display());
    }
}
