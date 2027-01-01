use std::{fs, path::Path, process::Command};
use super::{Resolution, DiscoveryError};

#[test]
fn feature_edges_enable_only_eligible_workspace_targets() -> Result<(), Box<dyn std::error::Error>>
{
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let root = dir.path();
    for name in ["app", "library", "external"] {
        let package = root.join(name);
        fs::create_dir_all(package.join("src"))?;
        fs::write(
            package.join("src/lib.rs"),
            "compile_error!(\"must not compile\");",
        )?;
        fs::write(
            package.join("Cargo.toml"),
            format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n"),
        )?;
    }
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers=['app','library']\nexclude=['external']\nresolver='3'",
    )?;
    fs::write(
        root.join("app/Cargo.toml"),
        r#"
        [package]
        name='app'
        version='0.1.0'
        edition='2024'
        [dependencies]
        library={path='../library',features=['fast']}
        external={path='../external'}
    "#,
    )?;
    fs::write(
        root.join("library/Cargo.toml"),
        r#"
        [package]
        name='library'
        version='0.1.0'
        edition='2024'
        [features]
        fast=[]
        extra=[]
        [[example]]
        name='enabled'
        path='enabled.rs'
        required-features=['fast']
        [[example]]
        name='disabled'
        path='disabled.rs'
        required-features=['fast','extra']
    "#,
    )?;
    fs::write(root.join("library/enabled.rs"), "fn main() {}")?;
    fs::write(root.join("library/disabled.rs"), "fn main() {}")?;
    assert!(
        Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(root)
            .status()?
            .success()
    );
    let graph = Resolution::load(root)?;
    assert_eq!(graph.members.len(), 2);
    let syntax = Resolution::syntax(root)?;
    for member in &graph.members {
        let candidate = syntax
            .members
            .iter()
            .find(|other| other.package.id == member.package.id)
            .ok_or("syntax member")?;
        assert_eq!(member.features, candidate.features);
    }
    let library = graph
        .members
        .iter()
        .find(|m| m.package.name == "library")
        .ok_or("library missing")?;
    assert!(library.features.iter().any(|feature| *feature == "fast"));
    let mut names = library
        .enabled_targets()
        .map(|target| target.name.as_str())
        .collect::<Vec<_>>();
    names.sort();
    assert_eq!(names, ["enabled", "library"]);
    assert!(!root.join("target").exists());
    Ok(())
}

#[test]
fn resolution_does_not_fall_back_or_modify_an_unlocked_project()
-> Result<(), Box<dyn std::error::Error>> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    fs::create_dir(dir.path().join("src"))?;
    fs::write(dir.path().join("src/lib.rs"), "")?;
    fs::write(
        dir.path().join("Cargo.toml"),
        "[workspace]\n[package]\nname='unlocked'\nversion='0.1.0'\nedition='2024'",
    )?;
    assert!(matches!(
        Resolution::load(dir.path()),
        Err(DiscoveryError::Metadata { .. })
    ));
    assert!(!dir.path().join("Cargo.lock").exists());
    Ok(())
}

#[test]
fn host_metadata_excludes_dependencies_for_impossible_targets()
-> Result<(), Box<dyn std::error::Error>> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let root = dir.path();
    for name in ["active", "foreign"] {
        let package = root.join(name);
        fs::create_dir_all(package.join("src"))?;
        fs::write(package.join("src/lib.rs"), "")?;
        fs::write(
            package.join("Cargo.toml"),
            format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n"),
        )?;
    }
    fs::create_dir(root.join("src"))?;
    fs::write(root.join("src/lib.rs"), "")?;
    fs::write(
        root.join("Cargo.toml"),
        r#"
[workspace]
exclude=["active","foreign"]
[package]
name="consumer"
version="0.1.0"
edition="2024"
[dependencies]
active={path="active"}
[target.'cfg(any())'.dependencies]
foreign={path="foreign"}
"#,
    )?;
    assert!(
        Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(root)
            .status()?
            .success()
    );
    let graph = crate::metadata(
        root,
        crate::Mode::Resolved,
        whippy_evidence::WorkspaceFeatures::Default,
    )?;
    assert!(graph.packages.iter().any(|p| p.name == "active"));
    assert!(!graph.packages.iter().any(|p| p.name == "foreign"));
    Ok(())
}

#[test]
fn syntax_discovery_does_not_resolve_external_dependencies()
-> Result<(), Box<dyn std::error::Error>> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let root = dir.path();
    fs::create_dir(root.join("src"))?;
    fs::write(root.join("src/lib.rs"), "")?;
    fs::write(
        root.join("Cargo.toml"),
        r#"
[package]
name="probe"
version="0.1.0"
edition="2024"
[workspace]
[features]
default=["first"]
first=["second"]
second=[]
unused=[]
[dependencies]
whippy_unavailable_offline_control="=99.99.99"
"#,
    )?;
    fs::write(root.join("Cargo.lock"), "version = 4\n")?;
    let graph = Resolution::syntax(root)?;
    let [member] = graph.members.as_slice() else {
        return Err("missing probe".into());
    };
    assert_eq!(
        member
            .features
            .iter()
            .map(|f| f.as_str())
            .collect::<Vec<_>>(),
        ["default", "first", "second"]
    );
    Ok(())
}
