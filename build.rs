fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=assets/termwiz.ico");
        winresource::WindowsResource::new()
            .set_icon("assets/termwiz.ico")
            .set("CompanyName", "BatchRouter")
            .set("ProductName", "TermWiz")
            .set("FileDescription", "TermWiz")
            .compile()
            .expect("Windows resource");
    }
}
