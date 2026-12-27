use super::*;
use std::fs;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Ask, Definition, Mode, Origin, Owner, Reason, Span, Unit, Want};

#[test]
fn separate_builtin_methods_from_lookalikes_and_missing_evidence() -> anyhow::Result<()> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let root = dir.path();
    fs::create_dir(root.join("src"))?;
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\n[package]\nname='control'\nversion='0.1.0'\nedition='2024'\n",
    )?;
    fs::write(root.join("build.rs"), "compile_error!(\"must not run\");")?;
    let source = "struct Mine; impl Mine { fn unwrap(self) {} } pub fn f(x:Option<u8>){Mine.unwrap(); x.unwrap(); x.missing();}";
    fs::write(root.join("src/lib.rs"), source)?;
    assert!(
        std::process::Command::new("cargo")
            .args(["generate-lockfile", "--offline"])
            .current_dir(root)
            .status()?
            .success()
    );
    let asks = SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter(|node| ra_ap_syntax::ast::MethodCallExpr::can_cast(node.kind()))
        .map(|node| Ask {
            span: Span {
                start: node.text_range().start().into(),
                end: node.text_range().end().into(),
            },
            want: Want::Definition,
        })
        .collect::<Vec<_>>();
    let unit = Unit {
        package: "control".into(),
        target: "control".into(),
        mode: Mode::Normal,
        cfg: [0; 32],
    };
    let mut requests = b"invalid\n".to_vec();
    for (path, text) in [
        ("src/lib.rs", source),
        ("src/lib.rs", "stale"),
        ("../outside.rs", ""),
        ("src/absent.rs", ""),
    ] {
        serde_json::to_writer(
            &mut requests,
            &Query {
                unit: unit.clone(),
                path: path.into(),
                digest: blake3::hash(text.as_bytes()),
                targets: Default::default(),
                asks: asks.clone(),
            },
        )?;
        requests.push(b'\n');
    }
    let mut out = Vec::new();
    serve(root, &[], requests.as_slice(), &mut out)?;
    let replies = std::str::from_utf8(&out)?
        .lines()
        .map(serde_json::from_str::<Response>)
        .collect::<Result<Vec<_>, _>>()?;
    let [
        Response::Unavailable {
            gap: Gap::InvalidRequest,
        },
        Response::Facts { facts },
        Response::Unavailable { gap: Gap::Changed },
        Response::Unavailable {
            gap: Gap::OutsideWorkspace,
        },
        Response::Unavailable { gap: Gap::Missing },
    ] = replies.as_slice()
    else {
        anyhow::bail!("unexpected replies {replies:?}")
    };
    let [mine, option, unknown] = facts.as_slice() else {
        anyhow::bail!("expected direct calls")
    };
    let method = |origin, path: &str| {
        Answer::Definition(Definition::Method {
            owner: Owner::Inherent {
                origin,
                path: path.into(),
            },
            name: "unwrap".into(),
        })
    };
    assert_eq!(mine.answer, method(Origin::Local, "Mine"));
    assert_eq!(option.answer, method(Origin::Builtin, "option::Option"));
    assert_eq!(unknown.answer, Answer::Unavailable(Reason::Unresolved));
    assert_eq!(
        Some(usize::try_from(option.ask.span.start)?),
        source.find("x.unwrap()")
    );
    assert!(!root.join("target/debug/build").exists());
    Ok(())
}
