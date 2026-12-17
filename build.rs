fn main() {
    #[cfg(target_os = "windows")]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/swarm.ico");
        res.set("ProductName", "Swarm");
        res.set("FileDescription", "Swarm Browser");
        res.set("OriginalFilename", "swarm.exe");
        res.set("InternalName", "swarm");
        if let Err(e) = res.compile() {
            println!("cargo:warning=Failed to embed Windows icon/metadata: {e}");
        }
    }
}
