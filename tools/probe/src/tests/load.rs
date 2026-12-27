#[test]
fn resolves_option_unwrap_without_building() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../scratch")
        .join(format!("control-{}", std::process::id()));
    std::fs::create_dir_all(root.join("src"))?;
    std::fs::write(
        root.join("Cargo.toml"),
        "[workspace]\n[package]\nname='control'\nversion='0.1.0'\nedition='2024'\n",
    )?;
    std::fs::write(
        root.join("build.rs"),
        "compile_error!(\"must never build\");",
    )?;
    std::fs::write(
        root.join("src/lib.rs"),
        "struct Mine; impl Mine { fn unwrap(self) {} }
         macro_rules! get { ($x:expr) => { $x.unwrap() } }
         pub fn take(x: Option<u8>) -> u8 { Mine.unwrap(); get!(x) }",
    )?;
    let methods = super::probe(&root)?;
    assert_eq!(methods, ["Mine::unwrap", "option::Option::unwrap"]);
    assert!(!root.join("target/debug/build").exists());
    Ok(())
}

#[test]
fn rejects_incomplete_offline_graph() -> Result<(), Box<dyn std::error::Error>> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../scratch")
        .join(format!("missing-dependency-{}", std::process::id()));
    std::fs::create_dir_all(root.join("src"))?;
    std::fs::write(
        root.join("Cargo.toml"),
        "[workspace]\n[package]\nname='incomplete'\nversion='0.1.0'\nedition='2024'\n\
         [dependencies]\nwhippy_missing_offline_control='=99.99.99'\n",
    )?;
    std::fs::write(root.join("src/lib.rs"), "pub fn local() {}")?;
    let Err(failure) = super::probe(&root) else {
        return Err("no-deps fallback must not pass".into());
    };
    assert!(format!("{failure:#}").contains("whippy_missing_offline_control"));
    Ok(())
}
