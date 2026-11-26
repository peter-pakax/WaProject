fn main() {
    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "waMic");
        res.set("FileDescription", "waMic - phone as microphone");
        let _ = res.compile();
    }
}
