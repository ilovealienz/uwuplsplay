fn main() {
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        let icon = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("icon.ico");
        res.set_icon(icon.to_str().unwrap());
        res.set_language(0x0409);
        res.compile().expect("failed to compile Windows resources");
    }
}
