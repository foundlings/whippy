use std::{fs, path::Path, rc::Rc};
use super::Cache;
use whippy_evidence::WorkspaceFeatures;

fn add(root: &Path, name: &str) -> std::io::Result<()> {
    let dir = root.join("packages").join(name);
    fs::create_dir_all(dir.join("src"))?;
    fs::write(dir.join("src/lib.rs"), "")?;
    fs::write(
        dir.join("Cargo.toml"),
        format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n"),
    )
}

#[test]
fn reuse_tracks_manifests_globs_lockfile_and_implicit_targets()
-> Result<(), Box<dyn std::error::Error>> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let root = dir.path();
    let workspace = root.join("Cargo.toml");
    let lock = root.join("Cargo.lock");
    fs::write(
        &workspace,
        "[workspace]\nmembers=['packages/*']\nresolver='3'",
    )?;
    fs::write(&lock, "version = 4\n")?;
    add(root, "foo")?;
    let mut cache = Cache::default();
    let initial = cache.syntax(root)?;
    fs::write(root.join("packages/foo/src/lib.rs"), "pub fn edited(){}")?;
    assert!(Rc::ptr_eq(&initial, &cache.syntax(root)?));
    fs::write(&lock, "version = 4\n# changed\n")?;
    let locked = cache.syntax(root)?;
    assert!(!Rc::ptr_eq(&initial, &locked));
    add(root, "bar")?;
    let expanded = cache.syntax(root)?;
    assert_eq!(expanded.members.len(), 2);
    let main = root.join("packages/foo/src/main.rs");
    fs::write(&main, "fn main(){}")?;
    let targets = cache.syntax(root)?;
    assert!(
        targets.members.iter().any(|m| m
            .package
            .targets
            .iter()
            .any(cargo_metadata::Target::is_bin))
    );
    let manifest = root.join("packages/foo/Cargo.toml");
    let mut text = fs::read_to_string(&manifest)?;
    text.push_str("[features]\ndefault=['fast']\nfast=[]\n");
    fs::write(&manifest, text)?;
    assert!(
        cache
            .syntax(root)?
            .members
            .iter()
            .any(|m| m.features.iter().any(|f| *f == "fast"))
    );
    fs::write(
        &workspace,
        "[workspace]\nmembers=['packages/foo']\nresolver='3'",
    )?;
    assert_eq!(cache.syntax(root)?.members.len(), 1);
    fs::write(manifest, "[broken")?;
    assert!(cache.syntax(root).is_err());
    Ok(())
}

#[test]
fn resolution_cache_watches_nonmember_dependencies_lock_and_cargo_configuration()
-> Result<(), Box<dyn std::error::Error>> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let root = dir.path();
    add(root, "consumer")?;
    add(root, "external")?;
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers=['packages/consumer']\nexclude=['packages/external']\nresolver='3'",
    )?;
    let consumer = root.join("packages/consumer/Cargo.toml");
    fs::write(
        &consumer,
        format!(
            "{}[dependencies]\nexternal={{path='../external'}}",
            fs::read_to_string(&consumer)?
        ),
    )?;
    assert!(
        std::process::Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(root)
            .status()?
            .success()
    );
    let mut cache = super::GraphCache::default();
    let initial = cache.resolve(root)?;
    assert_eq!(initial.workspace_members.len(), 1);
    assert_eq!(initial.packages.len(), 2);
    fs::write(
        root.join("packages/external/src/lib.rs"),
        "pub fn changed(){}",
    )?;
    assert!(Rc::ptr_eq(&initial, &cache.resolve(root)?));
    let manifest = root.join("packages/external/Cargo.toml");
    fs::write(
        &manifest,
        format!("{}[features]\nchanged=[]", fs::read_to_string(&manifest)?),
    )?;
    let updated = cache.resolve(root)?;
    assert!(!Rc::ptr_eq(&initial, &updated));
    assert!(
        updated
            .packages
            .iter()
            .any(|p| p.features.contains_key("changed"))
    );
    let lock = root.join("Cargo.lock");
    fs::write(&lock, format!("{}\n# edit", fs::read_to_string(&lock)?))?;
    let locked = cache.resolve(root)?;
    assert!(!Rc::ptr_eq(&updated, &locked));
    fs::create_dir(root.join(".cargo"))?;
    fs::write(root.join(".cargo/config.toml"), "[net]\noffline=true")?;
    assert!(!Rc::ptr_eq(&locked, &cache.resolve(root)?));
    fs::write(manifest, "broken")?;
    assert!(cache.resolve(root).is_err());
    Ok(())
}

#[test]
fn a_stored_graph_serves_a_later_process_until_an_input_changes()
-> Result<(), Box<dyn std::error::Error>> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let root = dir.path().join("project");
    let store = dir.path().join("store");
    add(&root, "foo")?;
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers=['packages/foo']\nresolver='3'",
    )?;
    assert!(
        std::process::Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(&root)
            .status()?
            .success()
    );
    super::GraphCache::stored_in(store.clone()).resolve(&root)?;
    let entry = fs::read_dir(&store)?
        .next()
        .ok_or("nothing stored")??
        .path();
    // A mark only the stored copy carries shows where the next answer is from.
    let marked =
        fs::read_to_string(&entry)?.replace("\"version\":\"0.1.0\"", "\"version\":\"9.9.9\"");
    fs::write(&entry, marked)?;
    let version = |root: &Path| -> Result<String, Box<dyn std::error::Error>> {
        let graph = super::GraphCache::stored_in(store.clone()).resolve(root)?;
        let package = graph.packages.first().ok_or("no package")?;
        Ok(package.version.to_string())
    };
    assert_eq!(version(&root)?, "9.9.9");
    let good = fs::read(&entry)?;
    fs::write(&entry, "{damaged")?;
    assert_eq!(version(&root)?, "0.1.0");
    assert_eq!(
        fs::read(&entry)?.len(),
        good.len(),
        "replaced, not added to"
    );
    assert_eq!(fs::read_dir(&store)?.count(), 1);
    let manifest = root.join("packages/foo/Cargo.toml");
    fs::write(
        &manifest,
        format!("{}[features]\nchanged=[]", fs::read_to_string(&manifest)?),
    )?;
    assert_eq!(version(&root)?, "0.1.0");
    Ok(())
}

#[test]
fn graph_cache_separates_default_and_no_default_feature_resolutions()
-> Result<(), Box<dyn std::error::Error>> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let root = dir.path();
    add(root, "consumer")?;
    add(root, "helper")?;
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers=['packages/consumer']\nexclude=['packages/helper']\nresolver='3'",
    )?;
    let consumer = root.join("packages/consumer/Cargo.toml");
    fs::write(
        &consumer,
        format!(
            "{}\n[features]\ndefault=['ready']\nready=['dep:helper']\n\n[dependencies]\nhelper={{path='../helper',optional=true}}\n\n[[bin]]\nname='tools'\npath='src/main.rs'\nrequired-features=['ready']\n",
            fs::read_to_string(&consumer)?
        ),
    )?;
    fs::write(root.join("packages/consumer/src/main.rs"), "fn main() {}")?;
    assert!(
        std::process::Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(root)
            .status()?
            .success()
    );
    let store = dir.path().join("store");
    let mut cache = super::GraphCache::stored_in(store.clone());
    let default = cache.resolve(root)?;
    let no_default = cache.resolve_with_features(root, WorkspaceFeatures::NoDefault)?;
    let default_again = cache.resolve(root)?;
    fn package(graph: &cargo_metadata::Metadata) -> Option<&cargo_metadata::Package> {
        graph
            .packages
            .iter()
            .find(|package| package.name == "consumer")
    }
    let default_package = package(&default).ok_or("default consumer missing")?;
    let no_default_package = package(&no_default).ok_or("no-default consumer missing")?;
    assert!(
        default_package
            .targets
            .iter()
            .any(cargo_metadata::Target::is_bin)
    );
    assert!(
        no_default_package
            .targets
            .iter()
            .any(cargo_metadata::Target::is_bin)
    );
    let default_node = default
        .resolve
        .as_ref()
        .and_then(|resolve| {
            resolve
                .nodes
                .iter()
                .find(|node| node.id == default_package.id)
        })
        .ok_or("default consumer resolution missing")?;
    let no_default_node = no_default
        .resolve
        .as_ref()
        .and_then(|resolve| {
            resolve
                .nodes
                .iter()
                .find(|node| node.id == no_default_package.id)
        })
        .ok_or("no-default consumer resolution missing")?;
    assert!(
        default_node
            .features
            .iter()
            .any(|feature| feature.as_str() == "ready")
    );
    assert!(
        !no_default_node
            .features
            .iter()
            .any(|feature| feature.as_str() == "ready")
    );
    assert!(
        default
            .packages
            .iter()
            .any(|package| package.name == "helper")
    );
    assert!(
        !no_default
            .packages
            .iter()
            .any(|package| package.name == "helper")
    );
    assert!(
        default_again
            .packages
            .iter()
            .any(|package| package.name == "helper")
    );
    let stored_default = super::GraphCache::stored_in(store).resolve(root)?;
    assert!(
        stored_default
            .packages
            .iter()
            .any(|package| package.name == "helper")
    );
    Ok(())
}

#[test]
fn metadata_paths_are_bounded_across_workspaces() {
    let paths = (0_usize..100_usize)
        .flat_map(|index| {
            [WorkspaceFeatures::Default, WorkspaceFeatures::NoDefault].map(|features| {
                crate::store::file(Path::new("cache"), Path::new(&index.to_string()), features)
            })
        })
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(paths.len(), 4);
}
