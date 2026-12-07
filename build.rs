use std::path::PathBuf;

fn main() {
    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
        let icon_path = manifest_dir.join("assets").join("folderhop.ico");
        let manifest_path = manifest_dir.join("assets").join("folderhop.manifest");

        println!("cargo:rerun-if-changed={}", icon_path.display());
        println!("cargo:rerun-if-changed={}", manifest_path.display());

        let mut res = winresource::WindowsResource::new();
        res.set_icon(icon_path.to_str().unwrap());
        res.set("ProductName", "FolderHop");
        res.set("FileDescription", "FolderHop - 文件夹快跳");
        res.set("OriginalFilename", "folderhop.exe");
        res.set("InternalName", "folderhop");
        res.set("LegalCopyright", "FolderHop");
        if let Err(e) = res.compile() {
            panic!("Failed to compile Windows resources: {e}");
        }

        // Embed manifest only on the main binary so `cargo test` binaries do not require UAC.
        println!("cargo:rustc-link-arg-bin=folderhop=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg-bin=folderhop=/MANIFESTUAC:NO");
        println!(
            "cargo:rustc-link-arg-bin=folderhop=/MANIFESTINPUT:{}",
            manifest_path.display()
        );
    }
}
