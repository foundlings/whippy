use std::{fs, path::Path};
use ra_ap_cfg::CfgOptions;
use ra_ap_intern::Symbol;
use ra_ap_syntax::Edition;
use whippy_source::{Input, SourceError};
use super::{Activation, ExternalPath, ModuleError, Origin, Root, Visit, walk};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn fixture(files: &[(&str, &str)]) -> std::io::Result<tempfile::TempDir> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    for (name, source) in files {
        let file = dir.path().join(name);
        if let Some(parent) = file.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(file, source)?;
    }
    Ok(dir)
}

fn logical<T>(visit: &Visit<'_, T>) -> String {
    visit
        .logical
        .iter()
        .map(|name| name.0.as_str())
        .collect::<Vec<_>>()
        .join("::")
}

#[test]
fn aliases_and_target_specific_paths_remain_independent() -> TestResult {
    let dir = fixture(&[
        (
            "root.rs",
            r#"
            #[cfg_attr(test, path="shared.rs")] mod original;
            #[cfg(test)] #[path="shared.rs"] mod alias;
            #[cfg(any())] mod absent;
            mod r#type;
        "#,
        ),
        ("original.rs", "mod sub;"),
        ("original/sub.rs", ""),
        ("shared.rs", "mod child;"),
        ("child.rs", ""),
        ("type/mod.rs", "#![cfg(not(test))] mod active;"),
        ("type/active.rs", ""),
    ])?;
    let path = dir.path().join("root.rs");
    let source = Input {
        path: &path,
        edition: Edition::Edition2024,
    };
    let normal = CfgOptions::default();
    let mut tests = CfgOptions::default();
    tests.insert_atom(Symbol::intern("test"));
    let visits = walk(&[
        Root {
            source,
            options: &normal,
            target: &"lib",
        },
        Root {
            source,
            options: &tests,
            target: &"test",
        },
    ]);
    let mut seen = Vec::new();
    for visit in visits {
        let name = logical(&visit);
        let source = visit.result?;
        let expected = if *visit.target == "test" && name == "type" {
            Activation::DisabledByInnerCfg
        } else {
            Activation::Active
        };
        assert_eq!(source.activation, expected);
        seen.push(format!("{}:{name}", visit.target));
    }
    seen.sort();
    assert_eq!(
        seen,
        [
            "lib:",
            "lib:original",
            "lib:original::sub",
            "lib:type",
            "lib:type::active",
            "test:",
            "test:alias",
            "test:alias::child",
            "test:original",
            "test:original::child",
            "test:type"
        ]
    );
    Ok(())
}

#[test]
fn external_visits_preserve_conventional_and_override_path_sources() -> TestResult {
    let dir = fixture(&[
        (
            "root.rs",
            "mod conventional; #[path=\"explicit/mod.rs\"] mod explicit;",
        ),
        ("conventional/mod.rs", "pub fn f() {}"),
        ("explicit/mod.rs", "pub fn g() {}"),
    ])?;
    let path = dir.path().join("root.rs");
    let cfg = CfgOptions::default();
    let visits = walk(&[Root {
        source: Input {
            path: &path,
            edition: Edition::Edition2024,
        },
        options: &cfg,
        target: &(),
    }]);
    let Ok([_, conventional, explicit]) = <[_; 3]>::try_from(visits) else {
        return Err("expected both external modules".into());
    };
    assert!(matches!(
        conventional.result?.origin,
        Origin::External {
            path: ExternalPath::Conventional,
            ..
        }
    ));
    assert!(matches!(
        explicit.result?.origin,
        Origin::External {
            path: ExternalPath::Override,
            ..
        }
    ));
    Ok(())
}

#[test]
fn relative_paths_follow_file_and_inline_directory_rules() -> TestResult {
    let dir = fixture(&[
        ("root.rs", "mod regular;"),
        (
            "regular.rs",
            r#"
            mod inline { #[path="alias.rs"] mod leaf; }
            #[path="custom"] mod inner { mod nested; }
            #[path="adjacent.rs"] mod other;
        "#,
        ),
        ("regular/inline/alias.rs", ""),
        ("custom/nested.rs", ""),
        ("adjacent.rs", ""),
    ])?;
    let path = dir.path().join("root.rs");
    let cfg = CfgOptions::default();
    let visits = walk(&[Root {
        source: Input {
            path: &path,
            edition: Edition::Edition2024,
        },
        options: &cfg,
        target: &(),
    }]);
    assert_eq!(visits.len(), 5);
    for visit in visits {
        visit.result?;
    }
    Ok(())
}

#[test]
fn bad_edges_are_findings_without_hiding_siblings() -> TestResult {
    let dir = fixture(&[
        (
            "root.rs",
            r#"mod absent; mod both; mod broken; #[path="./root.rs"] mod recursive; mod fine;"#,
        ),
        ("both.rs", ""),
        ("both/mod.rs", ""),
        ("broken.rs", "fn ("),
        ("fine.rs", ""),
    ])?;
    let path = dir.path().join("root.rs");
    let cfg = CfgOptions::default();
    let visits = walk(&[Root {
        source: Input {
            path: &path,
            edition: Edition::Edition2024,
        },
        options: &cfg,
        target: &(),
    }]);
    assert_eq!(visits.len(), 6);
    let result = |name: &str| {
        visits
            .iter()
            .find(|visit| logical(visit) == name)
            .map(|visit| &visit.result)
    };
    assert!(matches!(
        result("both"),
        Some(Err(ModuleError::Ambiguous { .. }))
    ));
    assert!(
        matches!(result("absent"),Some(Err(ModuleError::Inspect{source,..})) if source.kind()==std::io::ErrorKind::NotFound)
    );
    assert!(matches!(
        result("broken"),
        Some(Err(ModuleError::Source(SourceError::Parse { .. })))
    ));
    assert!(matches!(
        result("recursive"),
        Some(Err(ModuleError::Cycle { .. }))
    ));
    assert!(matches!(result("fine"), Some(Ok(_))));
    Ok(())
}

#[test]
fn aliases_share_facts_and_retain_distinct_declaration_ranges() -> TestResult {
    use super::{Extract, Origin, walk_with};
    use std::sync::Arc;
    struct Text(String);
    impl Extract for Text {
        fn extract(parsed: &whippy_source::Parsed<'_>) -> Self {
            Self(parsed.text.to_owned())
        }
    }
    let dir = fixture(&[
        (
            "root.rs",
            r#"#[allow(dead_code)] #[path="a.rs"] mod a; #[deny(dead_code)] #[path="a.rs"] mod b;"#,
        ),
        ("a.rs", "pub fn f() {}"),
    ])?;
    let path = dir.path().join("root.rs");
    let cfg = CfgOptions::default();
    let visits = walk_with::<_, Text>(&[Root {
        source: Input {
            path: &path,
            edition: Edition::Edition2024,
        },
        options: &cfg,
        target: &(),
    }]);
    let Ok([root, a, b]) = <[_; 3]>::try_from(visits) else {
        return Err("expected both aliases".into());
    };
    let root = root.result?;
    let a = a.result?;
    let b = b.result?;
    assert!(matches!(root.origin, Origin::Root));
    assert!(Arc::ptr_eq(&a.facts, &b.facts));
    assert_eq!(a.facts.0, "pub fn f() {}");
    for (source, level) in [(&a, "allow"), (&b, "deny")] {
        let Origin::External { parent, range, .. } = source.origin else {
            return Err("missing edge".into());
        };
        assert_eq!(parent.index(), 0);
        let declaration = root
            .facts
            .0
            .get(std::ops::Range::<usize>::from(range))
            .ok_or("bad range")?;
        assert!(declaration.contains(level));
    }
    Ok(())
}

#[test]
fn session_reuses_only_current_syntax_and_rechecks_the_graph() -> TestResult {
    use super::{Extract, Session};
    use std::sync::Arc;
    struct Text(String);
    impl Extract for Text {
        fn extract(parsed: &whippy_source::Parsed<'_>) -> Self {
            Self(parsed.text.to_owned())
        }
    }
    let dir = fixture(&[("root.rs", "mod a;"), ("a.rs", "pub fn f(){}")])?;
    let path = dir.path().join("root.rs");
    let cfg = CfgOptions::default();
    let roots = [Root {
        source: Input {
            path: &path,
            edition: Edition::Edition2024,
        },
        target: &(),
        options: &cfg,
    }];
    let mut session = Session::<Text>::default();
    let mut scan = || {
        session
            .walk(&roots)?
            .into_iter()
            .map(|v| v.result.map(|source| source.facts))
            .collect::<Result<Vec<_>, _>>()
    };
    let first = scan()?;
    let second = scan()?;
    let ([root, child], [again, same]) = (first.as_slice(), second.as_slice()) else {
        return Err("missing child".into());
    };
    assert!(Arc::ptr_eq(root, again) && Arc::ptr_eq(child, same));
    fs::write(dir.path().join("a.rs"), "pub fn g(){}")?;
    assert!(matches!(scan()?.as_slice(),[r,c] if Arc::ptr_eq(root,r) && c.0=="pub fn g(){}"));
    fs::remove_file(dir.path().join("a.rs"))?;
    assert!(matches!(scan(), Err(ModuleError::Inspect { .. })));
    fs::write(dir.path().join("a.rs"), "pub fn f(){}")?;
    assert!(matches!(scan()?.as_slice(),[_,c] if !Arc::ptr_eq(child,c)));
    Ok(())
}
