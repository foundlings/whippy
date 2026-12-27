use std::{fs, path::Path, process::Command};
use super::{Mode, host_units};
use whippy_discovery::resolution::Resolution;
use whippy_modules::{Root, walk};
use whippy_source::Input;

#[test]
fn host_features_and_harness_modes_select_real_module_edges()
-> Result<(), Box<dyn std::error::Error>> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let root = dir.path();
    fs::write(
        root.join("Cargo.toml"),
        r#"
        [workspace]
        [package]
        name="modes"
        version="0.1.0"
        edition="2024"
        [features]
        default=["fast"]
        fast=[]
        [[example]]
        name="also"
        test=true
    "#,
    )?;
    for subdir in ["src", "tests", "examples", "benches"] {
        fs::create_dir(root.join(subdir))?;
    }
    for file in [
        "src/main.rs",
        "tests/integration.rs",
        "examples/ordinary.rs",
        "examples/also.rs",
        "benches/manual.rs",
        "build.rs",
    ] {
        fs::write(root.join(file), "pub fn main() {}")?;
    }
    fs::write(
        root.join("src/lib.rs"),
        r#"
        #[cfg(all(feature="fast", clippy, any(unix,windows), not(test)))] mod normal;
        #[cfg(test)] mod harness;
        #[cfg(feature="disabled")] mod missing;
    "#,
    )?;
    fs::write(root.join("src/normal.rs"), "")?;
    fs::write(root.join("src/harness.rs"), "")?;
    assert!(
        Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(root)
            .status()?
            .success()
    );
    let graph = Resolution::load(root)?;
    let units = host_units(&graph)?;
    let mut contexts = units
        .iter()
        .map(|unit| {
            Ok((
                unit.target
                    .src_path
                    .as_std_path()
                    .strip_prefix(&graph.root)?,
                unit.mode,
            ))
        })
        .collect::<Result<Vec<_>, std::path::StripPrefixError>>()?;
    contexts.sort();
    use Mode::{Normal, Test};
    assert_eq!(
        contexts,
        [
            ("benches/manual.rs", Test),
            ("build.rs", Normal),
            ("examples/also.rs", Normal),
            ("examples/also.rs", Test),
            ("examples/ordinary.rs", Normal),
            ("src/lib.rs", Normal),
            ("src/lib.rs", Test),
            ("src/main.rs", Normal),
            ("src/main.rs", Test),
            ("tests/integration.rs", Test),
        ]
        .map(|(name, mode)| (Path::new(name), mode))
    );
    let roots = units
        .iter()
        .map(|unit| Root {
            source: Input {
                path: unit.target.src_path.as_std_path(),
                edition: unit.edition,
            },
            options: &unit.options,
            target: unit,
        })
        .collect::<Vec<_>>();
    let mut children = Vec::new();
    for visit in walk(&roots) {
        visit.result?;
        if let [name] = visit.logical.as_slice() {
            children.push((name.0.to_owned(), visit.target.mode));
        }
    }
    children.sort();
    assert_eq!(
        children,
        [("harness".to_owned(), Test), ("normal".to_owned(), Normal)]
    );
    assert!(!root.join("target").exists());
    Ok(())
}
