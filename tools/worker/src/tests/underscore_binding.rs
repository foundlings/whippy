use std::{fs, path::Path};

use whippy_evidence::{Answer, Ask, Mode, Query, Response, Span, Unit, Want};

#[test]
fn resolves_local_underscore_fields_and_excludes_phantom_and_double_underscore() -> anyhow::Result<()> {
    let source = r#"
use core::marker::PhantomData;
struct X<'a> {
    _x: &'a mut (u32, u32),
    __x: u32,
    _marker: PhantomData<u32>,
    #[allow(clippy::used_underscore_binding)]
    _allowed: u32,
}
fn main() {
    let mut left = (0, 0);
    let mut right = (0, 0);
    let mut c = X { _x: &mut left, __x: 0, _marker: PhantomData, _allowed: 0 };
    c._x;
    c._x = &mut right;
    *c._x;
    *c._x = (0, 0);
    (*c._x).0 = 0;
    c._x.0 = 0;
    c.__x;
    c._marker;
    c._allowed;
}
"#;
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let root = dir.path();
    fs::create_dir(root.join("src"))?;
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\n[package]\nname='control'\nversion='0.1.0'\nedition='2024'",
    )?;
    fs::write(root.join("src/main.rs"), source)?;
    anyhow::ensure!(
        std::process::Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(root)
            .status()?
            .success()
    );
    let expressions = [
        ("c._x;", "c._x", true),
        ("c._x =", "c._x", true),
        ("*c._x;", "c._x", true),
        ("*c._x =", "c._x", true),
        ("(*c._x).0", "c._x", true),
        ("c._x.0", "c._x", true),
        ("c.__x;", "c.__x", false),
        ("c._marker;", "c._marker", false),
        ("c._allowed;", "c._allowed", false),
    ];
    let asks = expressions
        .iter()
        .map(|(context, expression, _)| {
            let context_start = source
                .find(context)
                .ok_or_else(|| anyhow::anyhow!("missing context {context}"))?;
            let relative = source[context_start..]
                .find(expression)
                .ok_or_else(|| anyhow::anyhow!("missing expression {expression}"))?;
            let start = context_start + relative;
            Ok(Ask {
                span: Span {
                    start: u32::try_from(start)?,
                    end: u32::try_from(start + expression.len())?,
                },
                want: Want::UnderscoreBindingUse,
            })
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    let mut snapshot = crate::snapshot::Snapshot::load(root, &["control".to_owned()])?;
    let reply = snapshot.observe(&Query {
        unit: Unit {
            package: "control".into(),
            target: "control".into(),
            mode: Mode::Normal,
            cfg: [0; 32],
        },
        path: "src/main.rs".into(),
        digest: blake3::hash(source.as_bytes()),
        targets: Default::default(),
        asks,
    });
    let Response::Facts { facts } = reply else {
        anyhow::bail!("unexpected response: {reply:?}")
    };
    let actual = facts
        .into_iter()
        .map(|fact| fact.answer)
        .collect::<Vec<_>>();
    let expected = expressions
        .iter()
        .map(|(_, _, holds)| Answer::Holds(*holds))
        .collect::<Vec<_>>();
    anyhow::ensure!(actual == expected, "unexpected answers: {actual:?}");
    Ok(())
}
