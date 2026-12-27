use super::Gap;
use crate::view::validate;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn recovered_syntax_cannot_certify_a_missing_call() {
    let check = |source: &str| {
        validate(
            &SourceFile::parse(source, Edition::Edition2024),
            blake3::hash(source.as_bytes()),
        )
    };
    assert_eq!(check("fn f() { x.unwrap(); }"), Ok(()));
    assert_eq!(check("fn f() { x.unwrap("), Err(Gap::Syntax));
}

#[test]
fn selected_workspace_preserves_transitive_receivers_and_excludes_unrelated_sources()
-> anyhow::Result<()> {
    use std::{path::Path, fs};
    use whippy_evidence::{
        Answer, Ask, Definition, Mode, Origin, Owner, Query, Response, Span, Unit, Want,
    };
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let root = dir.path();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers=['app','middle','leaf','other']\nresolver='3'",
    )?;
    let app = "pub fn f() { middle::value().unwrap(); }";
    for (name, deps, src) in [
        ("app", "middle={path='../middle'}", app),
        (
            "middle",
            "alias={package='leaf',path='../leaf'}",
            "pub fn value()->alias::Value { alias::Value }",
        ),
        (
            "leaf",
            "",
            "pub struct Value; impl Value { pub fn unwrap(self){} }",
        ),
        ("other", "", "pub fn unrelated(){}"),
    ] {
        let path = root.join(name);
        fs::create_dir_all(path.join("src"))?;
        fs::write(
            path.join("Cargo.toml"),
            format!(
                "[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'\n[dependencies]\n{deps}"
            ),
        )?;
        fs::write(path.join("src/lib.rs"), src)?;
    }
    anyhow::ensure!(
        std::process::Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(root)
            .status()?
            .success()
    );
    let mut selected = super::Snapshot::load(root, &["app".to_owned()])?;
    let call = "middle::value().unwrap()";
    let start = app
        .find(call)
        .ok_or_else(|| anyhow::anyhow!("missing call"))?;
    let mut observe = |path: &str, src: &str| -> anyhow::Result<Response> {
        Ok(selected.observe(&Query {
            unit: Unit {
                package: "app".into(),
                target: "app".into(),
                mode: Mode::Normal,
                cfg: [0; 32],
            },
            path: path.into(),
            digest: blake3::hash(src.as_bytes()),
            targets: Default::default(),
            asks: vec![Ask {
                span: Span {
                    start: u32::try_from(start)?,
                    end: u32::try_from(start.saturating_add(call.len()))?,
                },
                want: Want::Definition,
            }],
        }))
    };
    let Response::Facts { facts } = observe("app/src/lib.rs", app)? else {
        anyhow::bail!("missing app")
    };
    assert!(facts.iter().any(|fact| matches!(
        &fact.answer,
        Answer::Definition(Definition::Method {
            owner: Owner::Inherent { origin: Origin::Local, path },
            ..
        }) if path == "Value"
    )));
    let unrelated = observe("other/src/lib.rs", "pub fn unrelated(){}")?;
    assert!(
        matches!(unrelated, Response::Unavailable { gap: Gap::Missing }),
        "{unrelated:?}"
    );
    Ok(())
}

#[test]
fn one_project_answers_test_and_normal_questions_in_turn() -> anyhow::Result<()> {
    use std::{path::Path, fs};
    use whippy_evidence::{Answer, Ask, Constant, Mode, Query, Response, Span, Unit, Want};
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let root = dir.path();
    fs::create_dir(root.join("src"))?;
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\n[package]\nname='control'\nversion='0.1.0'\nedition='2024'",
    )?;
    let source = "#[cfg(test)] fn gated() { let a = 40 + 2; } #[cfg(not(test))] fn plain() { let b = 60 + 3; }";
    fs::write(root.join("src/lib.rs"), source)?;
    anyhow::ensure!(
        std::process::Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(root)
            .status()?
            .success()
    );
    let mut snapshot = super::Snapshot::load(root, &["control".to_owned()])?;
    let mut typed = |mode, expression: &str| -> anyhow::Result<bool> {
        let start = source
            .find(expression)
            .ok_or_else(|| anyhow::anyhow!("missing {expression}"))?;
        let span = Span {
            start: u32::try_from(start)?,
            end: u32::try_from(start.saturating_add(expression.len()))?,
        };
        let reply = snapshot.observe(&Query {
            unit: Unit {
                package: "control".into(),
                target: "control".into(),
                mode,
                cfg: [0; 32],
            },
            path: "src/lib.rs".into(),
            digest: blake3::hash(source.as_bytes()),
            targets: Default::default(),
            asks: vec![
                Ask {
                    span,
                    want: Want::Type,
                },
                Ask {
                    span,
                    want: Want::Constant,
                },
            ],
        });
        let Response::Facts { facts } = reply else {
            anyhow::bail!("{reply:?}")
        };
        anyhow::ensure!(
            facts
                .iter()
                .any(|fact| matches!(fact.answer, Answer::Constant(Constant::Integer(_)))),
            "{facts:?}"
        );
        Ok(facts
            .iter()
            .any(|fact| matches!(fact.answer, Answer::Type(_))))
    };
    assert!(typed(Mode::Normal, "60 + 3")?);
    assert!(!typed(Mode::Normal, "40 + 2")?);
    assert!(typed(Mode::Test, "40 + 2")?);
    assert!(!typed(Mode::Test, "60 + 3")?);
    assert!(typed(Mode::Normal, "60 + 3")?);
    Ok(())
}

#[test]
fn parallel_answers_match_single_ones_in_request_order() -> anyhow::Result<()> {
    use std::{path::Path, fs};
    use whippy_evidence::{Ask, Mode, Query, Span, Unit, Want};
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let root = dir.path();
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\nmembers=['a','b','c','d','e']\nresolver='3'",
    )?;
    let source = |name: &str| {
        format!(
            "pub fn {name}() {{ let value = [{}u8; 2].len(); }}",
            name.len()
        )
    };
    let mut queries = Vec::new();
    for name in ["a", "b", "c", "d", "e"] {
        let path = root.join(name);
        fs::create_dir_all(path.join("src"))?;
        fs::write(
            path.join("Cargo.toml"),
            format!("[package]\nname='{name}'\nversion='0.1.0'\nedition='2024'"),
        )?;
        let text = source(name);
        fs::write(path.join("src/lib.rs"), &text)?;
        let start = text.find('[').ok_or_else(|| anyhow::anyhow!("no array"))?;
        let end = text.find(';').ok_or_else(|| anyhow::anyhow!("no end"))?;
        for mode in [Mode::Test, Mode::Normal] {
            queries.push(Query {
                unit: Unit {
                    package: name.into(),
                    target: name.into(),
                    mode,
                    cfg: [0; 32],
                },
                path: format!("{name}/src/lib.rs").into(),
                digest: blake3::hash(text.as_bytes()),
                targets: Default::default(),
                asks: vec![Ask {
                    span: Span {
                        start: u32::try_from(start)?,
                        end: u32::try_from(end)?,
                    },
                    want: Want::Type,
                }],
            });
        }
    }
    anyhow::ensure!(
        std::process::Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(root)
            .status()?
            .success()
    );
    let mut snapshot = super::Snapshot::load(root, &[])?;
    let together = snapshot.observe_all(&queries, 4)?;
    let alone = queries
        .iter()
        .map(|query| snapshot.observe(query))
        .collect::<Vec<_>>();
    assert_eq!(together, alone);
    assert_eq!(together.len(), 10);
    Ok(())
}

#[test]
fn mode_switch_keeps_the_loaded_dependency_sources() -> anyhow::Result<()> {
    use std::{fs, path::Path};
    use whippy_evidence::{Answer, Ask, Definition, Mode, Owner, Query, Response, Span, Unit, Want};

    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let root = dir.path();
    fs::create_dir_all(root.join("src"))?;
    fs::create_dir_all(root.join("provider/src"))?;
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\n[package]\nname='control'\nversion='0.1.0'\nedition='2024'\n[dependencies]\nprovider={path='provider'}",
    )?;
    fs::write(
        root.join("provider/Cargo.toml"),
        "[package]\nname='provider'\nversion='0.1.0'\nedition='2024'",
    )?;
    let provider_path = "provider/src/lib.rs";
    let original = "pub struct Before; impl Before { pub fn read(self) {} } pub fn value() -> Before { Before }";
    let edited = original.replace("Before", "After");
    fs::write(root.join(provider_path), original)?;
    let source = "#[cfg(not(test))] fn normal() { provider::value().read(); } #[cfg(test)] fn testing() { provider::value().read(); }";
    fs::write(root.join("src/lib.rs"), source)?;
    anyhow::ensure!(
        std::process::Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(root)
            .status()?
            .success()
    );

    let query = |mode, path: &str, text: &str| Query {
        unit: Unit {
            package: "control".into(),
            target: "control".into(),
            mode,
            cfg: [0; 32],
        },
        path: path.into(),
        digest: blake3::hash(text.as_bytes()),
        targets: Default::default(),
        asks: Vec::new(),
    };
    let owners = |snapshot: &mut super::Snapshot, mode| -> anyhow::Result<Vec<Option<String>>> {
        let mut query = query(mode, "src/lib.rs", source);
        for (start, call) in source.match_indices("provider::value().read()") {
            query.asks.push(Ask {
                span: Span {
                    start: u32::try_from(start)?,
                    end: u32::try_from(start + call.len())?,
                },
                want: Want::Definition,
            });
        }
        let response = snapshot.observe(&query);
        let Response::Facts { facts } = response else {
            anyhow::bail!("{response:?}");
        };
        Ok(facts
            .into_iter()
            .map(|fact| {
                if let Answer::Definition(Definition::Method {
                    owner: Owner::Inherent { path, .. },
                    ..
                }) = fact.answer
                {
                    Some(path)
                } else {
                    None
                }
            })
            .collect())
    };

    let mut snapshot = super::Snapshot::load(root, &[])?;
    assert_eq!(
        owners(&mut snapshot, Mode::Normal)?,
        [Some("Before".into()), None]
    );
    fs::write(root.join(provider_path), &edited)?;
    assert_eq!(
        owners(&mut snapshot, Mode::Test)?,
        [None, Some("Before".into())]
    );
    assert!(matches!(
        snapshot.observe(&query(Mode::Test, provider_path, &edited)),
        Response::Unavailable { gap: Gap::Changed }
    ));
    assert_eq!(
        owners(&mut snapshot, Mode::Normal)?,
        [Some("Before".into()), None]
    );
    drop(snapshot);

    let mut fresh = super::Snapshot::load(root, &[])?;
    assert_eq!(
        owners(&mut fresh, Mode::Test)?,
        [None, Some("After".into())]
    );
    Ok(())
}
