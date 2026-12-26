fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=Cargo.toml");
    println!("cargo::rerun-if-changed=assets/autoclicker.ico");
    println!("cargo::rerun-if-changed=assets/autoclicker.manifest");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/autoclicker.ico");
        res.set_manifest_file("assets/autoclicker.manifest");
        res.set_language(0x0804); // 简体中文 (zh-CN)
        if let Err(err) = res.compile() {
            panic!("failed to compile Windows resources: {err}");
        }
    }
}
