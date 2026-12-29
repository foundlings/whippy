use std::{fs, path::Path};

use whippy_evidence::{Answer, Ask, Mode, Query, Response, Span, Unit, Want};

fn span(source: &str, text: &str) -> anyhow::Result<Span> {
    let start = source
        .find(text)
        .ok_or_else(|| anyhow::anyhow!("missing control text {text}"))?;
    let start = u32::try_from(start)?;
    let end = start
        .checked_add(u32::try_from(text.len())?)
        .ok_or_else(|| anyhow::anyhow!("control span overflow"))?;
    Ok(Span { start, end })
}

#[test]
fn rebase_callee_bound_types_before_proving_borrowed_arguments() -> anyhow::Result<()> {
    let source = r#"
use std::ops::Deref;
use std::path::PathBuf;
fn as_ref<T: AsRef<str>>(_: T) {}
fn deref<T: Deref<Target = str>>(_: T) {}
fn opaque(_: impl AsRef<str>) {}
fn as_ref_slice<A, B: AsRef<[A]>>(_: B) {}
fn deref_slice<A, B: Deref<Target = [A]>>(_: B) {}
fn opaque_slice<A>(_: impl AsRef<[A]>) {}
fn paired<T: AsRef<str>, A, B: AsRef<[A]>>(_: T, _: B) {}
fn paired_reversed<A, B: AsRef<[A]>, T: AsRef<str>>(_: B, _: T) {}
fn pair<T: AsRef<str>>(_: T, _: T) {}
fn returns<T: AsRef<str>>(value: T) -> T { value }
fn concrete(_: String) {}
#[derive(Clone)]
struct OwnedBytes(Vec<u8>);
impl Deref for OwnedBytes {
    type Target = [u8];
    fn deref(&self) -> &Self::Target { &self.0 }
}
fn deref_bytes<T: Deref<Target = [u8]>>(_: T) {}
struct Bytes(Vec<u8>);
impl ToString for Bytes { fn to_string(&self) -> String { String::from("bytes") } }
impl AsRef<[u8]> for Bytes { fn as_ref(&self) -> &[u8] { &self.0 } }
fn consume_bytes<T: AsRef<[u8]>>(_: T) {}
async fn consume_async<T: AsRef<str>>(_: T) {}
fn positive_controls(
    as_value: &str,
    deref_value: &str,
    opaque_value: &str,
    as_slice_value: &[u8],
    deref_slice_value: &[u8],
    opaque_slice_value: &[u8],
    as_array_value: [&str; 1],
    as_array_ref_value: &[&str; 1],
    paired_value: &str,
    paired_array: [&str; 1],
    reversed_array: [u8; 1],
    reversed_value: &str,
) {
    as_ref(as_value.to_owned());
    deref(deref_value.to_owned());
    opaque(opaque_value.to_owned());
    as_ref_slice(as_slice_value.to_owned());
    deref_slice(deref_slice_value.to_owned());
    opaque_slice(opaque_slice_value.to_owned());
    as_ref_slice(as_array_value.to_owned());
    opaque_slice(as_array_ref_value.to_owned());
    paired(paired_value.to_owned(), paired_array.to_owned());
    paired_reversed(reversed_array.to_owned(), reversed_value.to_owned());
}
fn negative_controls(pair_value: &str, returns_value: &str, concrete_value: &str) {
    pair(pair_value.to_owned(), String::new());
    let _ = returns(returns_value.to_owned());
    concrete(concrete_value.to_owned());
}
fn custom_conversion_controls(owned: OwnedBytes, bytes: &Bytes) {
    deref_bytes(owned.to_owned());
    consume_bytes(bytes.to_string());
}
async fn async_chain_control() {
    consume_async(PathBuf::new().to_string_lossy().to_string()).await;
}
"#;
    let dir = tempfile::tempdir_in(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch"))?;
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
    let positive = [
        span(source, "as_value.to_owned()")?,
        span(source, "deref_value.to_owned()")?,
        span(source, "opaque_value.to_owned()")?,
        span(source, "as_slice_value.to_owned()")?,
        span(source, "deref_slice_value.to_owned()")?,
        span(source, "opaque_slice_value.to_owned()")?,
        span(source, "as_array_value.to_owned()")?,
        span(source, "as_array_ref_value.to_owned()")?,
        span(source, "paired_value.to_owned()")?,
        span(source, "paired_array.to_owned()")?,
        span(source, "reversed_array.to_owned()")?,
        span(source, "reversed_value.to_owned()")?,
    ];
    // These bounds come from helper items while each conversion receiver is
    // typed in `positive_controls`; their HIR type owners differ.
    let positive_first = positive
        .first()
        .copied()
        .ok_or_else(|| anyhow::anyhow!("missing positive control"))?;
    let negative = [
        span(source, "pair_value.to_owned()")?,
        span(source, "returns_value.to_owned()")?,
        span(source, "concrete_value.to_owned()")?,
        span(source, "owned.to_owned()")?,
        span(source, "bytes.to_string()")?,
        span(source, "PathBuf::new().to_string_lossy().to_string()")?,
    ];
    let asks = positive
        .into_iter()
        .map(|span| (span, true))
        .chain(negative.into_iter().map(|span| (span, false)))
        .map(|(span, _expected)| Ask {
            span,
            want: Want::UnnecessaryToOwned,
        })
        .collect::<Vec<_>>();
    let expected = [
        Answer::Holds(true),
        Answer::Holds(true),
        Answer::Holds(true),
        Answer::Holds(true),
        Answer::Holds(true),
        Answer::Holds(true),
        Answer::Holds(true),
        Answer::Holds(true),
        Answer::Holds(true),
        Answer::Holds(true),
        Answer::Holds(true),
        Answer::Holds(true),
        Answer::Holds(false),
        Answer::Holds(false),
        Answer::Holds(false),
        Answer::Holds(false),
        Answer::Holds(false),
        Answer::Holds(false),
    ];
    let mut snapshot = crate::snapshot::Snapshot::load(root, &["control".to_owned()])?;
    for mode in [Mode::Normal, Mode::Test] {
        let reply = snapshot.observe(&Query {
            unit: Unit {
                package: "control".into(),
                target: "control".into(),
                mode,
                cfg: [0; 32],
            },
            path: "src/main.rs".into(),
            digest: blake3::hash(source.as_bytes()),
            targets: Default::default(),
            asks: asks.clone(),
        });
        let Response::Facts { facts } = reply else {
            anyhow::bail!("no unnecessary_to_owned evidence: {reply:?}")
        };
        let answers = facts
            .into_iter()
            .map(|fact| fact.answer)
            .collect::<Vec<_>>();
        assert_eq!(answers, expected);
    }

    let edited = source.replace(
        "fn as_ref<T: AsRef<str>>",
        "fn as_ref<T: std::fmt::Display>",
    );
    fs::write(root.join("src/main.rs"), &edited)?;
    drop(snapshot);
    let mut changed = crate::snapshot::Snapshot::load(root, &["control".to_owned()])?;
    let changed_span = span(&edited, "as_value.to_owned()")?;
    let changed_reply = changed.observe(&Query {
        unit: Unit {
            package: "control".into(),
            target: "control".into(),
            mode: Mode::Normal,
            cfg: [0; 32],
        },
        path: "src/main.rs".into(),
        digest: blake3::hash(edited.as_bytes()),
        targets: Default::default(),
        asks: vec![Ask {
            span: changed_span,
            want: Want::UnnecessaryToOwned,
        }],
    });
    let Response::Facts { facts } = changed_reply else {
        anyhow::bail!("no edited evidence: {changed_reply:?}")
    };
    let [fact] = facts.as_slice() else {
        anyhow::bail!("expected one edited fact")
    };
    assert_eq!(fact.answer, Answer::Holds(false));

    fs::write(root.join("src/main.rs"), source)?;
    drop(changed);
    let mut restored = crate::snapshot::Snapshot::load(root, &["control".to_owned()])?;
    let restored_reply = restored.observe(&Query {
        unit: Unit {
            package: "control".into(),
            target: "control".into(),
            mode: Mode::Test,
            cfg: [0; 32],
        },
        path: "src/main.rs".into(),
        digest: blake3::hash(source.as_bytes()),
        targets: Default::default(),
        asks: vec![Ask {
            span: positive_first,
            want: Want::UnnecessaryToOwned,
        }],
    });
    let Response::Facts { facts } = restored_reply else {
        anyhow::bail!("no restored evidence: {restored_reply:?}")
    };
    let [fact] = facts.as_slice() else {
        anyhow::bail!("expected one restored fact")
    };
    assert_eq!(fact.answer, Answer::Holds(true));
    Ok(())
}
