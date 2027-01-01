use super::{Level, Lint, PolicyError, Workspace};
use Level::{Allow, Warn, Deny, Forbid};

const ARGUMENTS: Lint<'static> = Lint {
    name: "clippy::too_many_arguments",
    groups: &["clippy::all", "clippy::complexity"],
    default: Warn,
};
const UNUSED: Lint<'static> = Lint {
    name: "unused_variables",
    groups: &["unused"],
    default: Warn,
};

#[test]
fn workspace_requires_explicit_inheritance() -> Result<(), PolicyError> {
    let workspace = Workspace::parse(include_str!("../../../../Cargo.toml"))?;
    let unwrap = Lint {
        name: "clippy::unwrap_used",
        groups: &["clippy::restriction"],
        default: Allow,
    };
    let inherited = workspace.package("[lints]\nworkspace=true")?;
    assert_eq!(inherited.level(&unwrap), Deny);
    assert_eq!(inherited.check_cfg(), ["cfg(whippy_fixture)", "cfg(loom)"]);
    assert_eq!(workspace.package("")?.level(&unwrap), Allow);
    assert_eq!(
        workspace
            .package("[lints.clippy]\nunwrap_used='warn'")?
            .level(&unwrap),
        Warn
    );
    Ok(())
}

#[test]
fn apply_priority_then_reverse_unqualified_name_order() -> Result<(), PolicyError> {
    let ws = Workspace::parse("")?;
    let levels = ws.package(
        r#"
        [lints.rust]
        unused_variables="allow"
        unused="warn"
        [lints.clippy]
        all={level="deny",priority=-1}
        too_many_arguments="allow"
    "#,
    )?;
    assert_eq!(levels.level(&UNUSED), Warn);
    assert_eq!(levels.level(&ARGUMENTS), Allow);
    let same = ws.package("[lints.clippy]\ntoo_many_arguments='allow'\nall='deny'")?;
    assert_eq!(same.level(&ARGUMENTS), Deny);
    let other = ws.package(
        "[lints.clippy]\ncomplexity='deny'\ntoo-many-arguments={level='warn',priority=1}",
    )?;
    assert_eq!(other.level(&ARGUMENTS), Warn);
    Ok(())
}

#[test]
fn forbid_is_sticky_and_warnings_only_changes_warn() -> Result<(), PolicyError> {
    let ws = Workspace::parse("")?;
    let levels = ws.package(
        r#"
        [lints.rust]
        warnings="deny"
        unused_variables="allow"
        [lints.clippy]
        too_many_arguments={level="forbid", priority=-1}
        all="allow"
    "#,
    )?;
    assert_eq!(levels.level(&ARGUMENTS), Forbid);
    assert_eq!(levels.level(&UNUSED), Allow);
    assert_eq!(
        levels.level(&Lint {
            name: "dead_code",
            groups: &["unused"],
            default: Warn
        }),
        Deny
    );
    Ok(())
}

#[test]
fn bad_or_ambiguous_policy_does_not_become_defaults() -> Result<(), PolicyError> {
    let ws = Workspace::parse("")?;
    assert!(matches!(
        ws.package("[lints]\nworkspace=true"),
        Err(PolicyError::MissingWorkspace)
    ));
    assert!(matches!(
        ws.package("[lints]\nworkspace=true\n[lints.rust]\nunused='deny'"),
        Err(PolicyError::Mixed)
    ));
    assert!(matches!(
        ws.package("[lints.clippy]\nunwrap_used='sometimes'"),
        Err(PolicyError::Manifest(_))
    ));
    Ok(())
}

#[test]
fn ordered_commands_do_not_mutate_inherited_manifests() -> Result<(), PolicyError> {
    let ws = Workspace::parse("[workspace.lints.clippy]\nall = 'deny'")?;
    let manifest = "[lints]\nworkspace = true";
    let mut options = super::Overrides::default();
    options.push(Allow, "clippy::too-many-arguments");
    let quiet = ws.package_with(manifest, &options)?;
    options.push(Warn, "clippy::complexity");
    options.push(Deny, "warnings");
    let strict = ws.package_with(manifest, &options)?;
    assert_eq!(ws.package(manifest)?.level(&ARGUMENTS), Deny);
    assert_eq!(quiet.level(&ARGUMENTS), Allow);
    assert_eq!(strict.base(&ARGUMENTS).lint, Warn);
    assert_eq!(strict.level(&ARGUMENTS), Deny);
    assert_eq!(strict.level(&UNUSED), Deny);
    let protected = ws.package_with("[lints.clippy]\ntoo_many_arguments='forbid'", &options)?;
    assert_eq!(protected.level(&ARGUMENTS), Forbid);
    Ok(())
}

#[test]
fn all_includes_default_metadata_without_explicit_all() -> Result<(), PolicyError> {
    let lint = Lint {
        name: "clippy::approx_constant",
        groups: &["clippy::default", "clippy::correctness"],
        default: Deny,
    };
    let restriction = Lint {
        name: "clippy::unwrap_used",
        groups: &["clippy::restriction"],
        default: Allow,
    };
    let workspace = Workspace::parse("")?;
    let levels = workspace.package("[lints.clippy]\nall='warn'")?;
    assert_eq!(levels.level(&lint), Warn);
    assert_eq!(levels.level(&ARGUMENTS), Warn);
    assert_eq!(levels.level(&restriction), Allow);
    assert_eq!(levels.level(&UNUSED), Warn);
    Ok(())
}

#[test]
fn default_and_all_selectors_match_symmetrically() -> Result<(), PolicyError> {
    let levels = Workspace::parse("")?.package("")?;
    for groups in [&["clippy::all"], &["clippy::default"]] {
        let member = Lint {
            name: "clippy::useless_conversion",
            groups,
            default: Warn,
        };
        for selector in ["clippy::default", "clippy::all"] {
            assert!(levels.matches_selector(&member, selector));
        }
    }
    let nursery = Lint {
        name: "clippy::needless_collect",
        groups: &["clippy::nursery"],
        default: Allow,
    };
    let unrelated = Lint {
        name: "unused_variables",
        groups: &["unused"],
        default: Warn,
    };
    for selector in ["clippy::default", "clippy::all"] {
        assert!(!levels.matches_selector(&nursery, selector));
        assert!(!levels.matches_selector(&unrelated, selector));
    }
    assert!(levels.matches_selector(&unrelated, "unused"));
    Ok(())
}
