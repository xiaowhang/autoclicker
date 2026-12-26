fn main() {
    println!("cargo:rerun-if-changed=assets/autoclicker.ico");

    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/autoclicker.ico");
        res.set("ProductName", "AutoClicker");
        res.set("FileDescription", "AutoClicker 鼠标键盘自动点击器");
        res.set("InternalName", "autoclicker");
        res.set("OriginalFilename", "autoclicker.exe");
        if let Err(err) = res.compile() {
            panic!("failed to compile Windows icon resource: {err}");
        }
    }
}
