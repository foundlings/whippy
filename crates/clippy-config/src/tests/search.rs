use std::{path::Path, fs, sync::Arc};
use super::{Search, Error};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn fixture() -> std::io::Result<tempfile::TempDir> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    tempfile::tempdir_in(scratch)
}

#[test]
fn pinned_settings_retain_restriction_identity_and_reasons() -> TestResult {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../corpus/settings");
    let settings = Search::default().load(&path)?;
    assert_eq!(settings.too_many_arguments_threshold, 6);
    assert_eq!(settings.large_error_threshold, 192);
    assert!(settings.disallowed_methods.iter().any(|r| {
        r.path == "std::env::set_var"
            && r.reason
                .as_deref()
                .is_some_and(|reason| reason.contains("global env"))
    }));
    assert!(
        settings
            .disallowed_types
            .iter()
            .any(|r| r.path == "std::sync::Mutex")
    );
    assert!(
        settings
            .disallowed_macros
            .iter()
            .any(|r| r.path == "std::println")
    );
    Ok(())
}

#[test]
fn nearest_file_replaces_parent_and_dot_file_wins() -> TestResult {
    let dir = fixture()?;
    let child = dir.path().join("child");
    let grandchild = child.join("grandchild");
    fs::create_dir_all(&grandchild)?;
    fs::write(
        dir.path().join("clippy.toml"),
        "too-many-arguments-threshold=4",
    )?;
    fs::write(child.join("clippy.toml"), "too-many-arguments-threshold=9")?;
    fs::write(
        child.join(".clippy.toml"),
        r#"
       disallowed-methods=["std::fs::read",{path="f::old",replacement="f::new",allow-invalid=true}]
    "#,
    )?;
    let mut search = Search::default();
    let local = search.load(&grandchild)?;
    assert_eq!(local.too_many_arguments_threshold, 7);
    assert!(
        matches!(local.disallowed_methods.as_slice(),[plain, rich] if plain.path=="std::fs::read" && plain.reason.is_none() && rich.replacement.as_deref()==Some("f::new") && rich.allow_invalid)
    );
    assert!(Arc::ptr_eq(&local, &search.load(&child)?));
    assert_eq!(
        Search::new(Some(dir.path().to_owned()))
            .load(&child)?
            .too_many_arguments_threshold,
        4
    );
    Ok(())
}

#[test]
fn broken_nearest_config_never_falls_through_to_ancestor() -> TestResult {
    let dir = fixture()?;
    let child = dir.path().join("child");
    fs::create_dir(&child)?;
    fs::write(
        dir.path().join("clippy.toml"),
        "too-many-arguments-threshold=4",
    )?;
    let path = child.join("clippy.toml");
    fs::write(&path, "too-many-arguments-threshold='many'")?;
    assert!(matches!(Search::default().load(&child),Err(Error::Parse{path:bad,..}) if bad==path));
    fs::write(&path, [0xff_u8])?;
    assert!(matches!(Search::default().load(&child),Err(Error::Read{path:bad,..}) if bad==path));
    Ok(())
}

#[test]
fn configured_policy_edits_and_invalid_forms_are_explicit() -> TestResult {
    use super::settings::Settings;
    let before: Settings =
        toml::from_str("excessive-nesting-threshold = 3\ndisallowed-fields = ['a::S::x']")?;
    let after: Settings =
        toml::from_str("excessive-nesting-threshold = 0\ndisallowed-fields = ['a::S::y']")?;
    assert!(after.additions(&before).policy_changed);
    assert!(
        toml::from_str::<Settings>("enforced-import-renames = [{ path = 'a::Value' }]").is_err()
    );
    assert!(
        toml::from_str::<Settings>(
            "await-holding-invalid-types = [{ path = 'a::Guard', unknown = true }]"
        )
        .is_err()
    );
    Ok(())
}

#[test]
fn restriction_additions_keep_changed_mode_scoped() -> TestResult {
    use super::settings::{Restriction, Settings};

    let before: Settings = toml::from_str(
        "disallowed-methods = ['a::old_method']\n\
         disallowed-types = ['a::OldType']\n\
         disallowed-macros = ['a::old_macro']\n\
         excessive-nesting-threshold = 3",
    )?;
    let after: Settings = toml::from_str(
        "disallowed-methods = ['a::old_method', 'a::new_method']\n\
         disallowed-types = ['a::OldType', 'a::NewType']\n\
         disallowed-macros = ['a::old_macro', 'a::new_macro']\n\
         excessive-nesting-threshold = 3",
    )?;
    let delta = after.additions(&before);
    for (entries, expected) in [
        (delta.disallowed_methods, "a::new_method"),
        (delta.disallowed_types, "a::NewType"),
        (delta.disallowed_macros, "a::new_macro"),
    ] {
        assert!(matches!(entries.as_slice(), [Restriction { path, .. }] if path == expected));
    }
    assert!(!delta.policy_changed);

    let mut changed_threshold = after;
    changed_threshold.excessive_nesting_threshold = 2;
    assert!(changed_threshold.additions(&before).policy_changed);
    Ok(())
}
