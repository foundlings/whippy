use std::{fs, path::Path};

use cargo_metadata::Edition;

use super::{DiscoveryError, Workspace};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn fixture() -> std::io::Result<tempfile::TempDir> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    tempfile::tempdir_in(scratch)
}

#[test]
fn shared_build_source_keeps_each_package_and_edition() -> TestResult {
    let dir = fixture()?;
    let root = dir.path();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers=['a','b']\nresolver='3'",
    )?;
    fs::write(
        root.join("shared.rs"),
        "compile_error!(\"must not build\");",
    )?;
    for (name, edition) in [("a", "2021"), ("b", "2024")] {
        let package = root.join(name);
        fs::create_dir_all(package.join("src"))?;
        fs::write(package.join("src/lib.rs"), "invalid Rust")?;
        fs::write(
            package.join("Cargo.toml"),
            format!(
                "[package]\nname='{name}'\nversion='0.1.0'\nedition='{edition}'\nbuild='../shared.rs'\n\
             [dependencies]\nwhippy_missing_offline_control='=99.99.99'\n"
            ),
        )?;
    }
    let workspace = Workspace::discover(&root.join("a"))?;
    assert_eq!(workspace.root, root.canonicalize()?);
    assert_eq!(workspace.members.len(), 2);
    let edges = workspace
        .targets()
        .filter(|edge| edge.target.is_custom_build())
        .map(|edge| {
            Ok((
                edge.package.name.as_str(),
                edge.target.edition,
                edge.target.src_path.as_std_path().canonicalize()?,
            ))
        })
        .collect::<std::io::Result<Vec<_>>>()?;
    let shared = root.join("shared.rs").canonicalize()?;
    assert_eq!(edges.len(), 2);
    assert!(edges.iter().any(|(name, edition, path)| *name == "a"
        && *edition == Edition::E2021
        && path == &shared));
    assert!(edges.iter().any(|(name, edition, path)| *name == "b"
        && *edition == Edition::E2024
        && path == &shared));
    assert_eq!(
        workspace
            .targets()
            .filter(|edge| edge.target.is_lib())
            .count(),
        2
    );
    assert!(!root.join("target").exists());
    Ok(())
}

#[test]
fn metadata_failure_is_distinct_from_an_empty_workspace() -> TestResult {
    let dir = fixture()?;
    let manifest = dir.path().join("Cargo.toml");
    fs::write(&manifest, "[workspace]\nmembers=[]\nresolver='3'")?;
    assert_eq!(Workspace::discover(dir.path())?.targets().count(), 0);
    fs::write(&manifest, "[workspace")?;
    assert!(
        matches!(Workspace::discover(dir.path()), Err(DiscoveryError::Metadata { directory, .. }) if directory == dir.path())
    );
    Ok(())
}
