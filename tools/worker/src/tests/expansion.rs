use std::{fs, path::Path};
use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Ask, Mode, Query, Response, Skipped, Span, Targets, Unit, Want};

#[test]
fn every_limit_and_unknown_name_is_an_answer() -> anyhow::Result<()> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let root = dir.path();
    fs::create_dir(root.join("src"))?;
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\n[package]\nname='control'\nversion='0.1.0'\nedition='2024'",
    )?;
    let source = "macro_rules! again { () => { panic; again!() } }
        macro_rules! grow { ($($t:tt)*) => { panic; grow!($($t)* x) } }
        macro_rules! double { ($($t:tt)*) => { panic; double!($($t)* $($t)*) } }
        fn f() { again!(); grow!(); double!(a b c d e f g h); missing!(); }";
    fs::write(root.join("src/lib.rs"), source)?;
    anyhow::ensure!(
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
        .filter(|node| ast::MacroCall::can_cast(node.kind()))
        .map(|node| Ask {
            span: Span {
                start: node.text_range().start().into(),
                end: node.text_range().end().into(),
            },
            want: Want::Expansion,
        })
        .collect::<Vec<_>>();
    let mut snapshot = crate::snapshot::Snapshot::load(root, &["control".to_owned()])?;
    let reply = snapshot.observe(&Query {
        unit: Unit {
            package: "control".into(),
            target: "control".into(),
            mode: Mode::Normal,
            cfg: [0; 32],
        },
        path: "src/lib.rs".into(),
        digest: blake3::hash(source.as_bytes()),
        targets: Targets {
            names: ["panic".to_owned()].into(),
            invoked: Default::default(),
            listed: Default::default(),
            unwraps: false,
            template_casts: false,
            template_fields: false,
            template_arithmetic: false,
            literal_macros: Default::default(),
        },
        asks,
    });
    let Response::Facts { facts } = reply else {
        anyhow::bail!("{reply:?}")
    };
    let reasons = facts
        .iter()
        .map(|fact| match &fact.answer {
            Answer::Expansion(expansion) => expansion.unexpanded.first().map(|left| left.reason),
            Answer::Type(_)
            | Answer::ClonedCopyItem(_)
            | Answer::DerefMethod(_)
            | Answer::UnwrapInResult(_)
            | Answer::TryErr(_)
            | Answer::AdtTypeParameterNames(_)
            | Answer::StringReference(_)
            | Answer::BorrowedComparison(_)
            | Answer::ForgottenValue(_)
            | Answer::RecordFields(_)
            | Answer::MissingTraitMethods(_)
            | Answer::FullDrain(_)
            | Answer::Definition(_)
            | Answer::ManualPopIf(_)
            | Answer::Constant(_)
            | Answer::UnsignedOperands(_)
            | Answer::Indexing(_)
            | Answer::MacroStability(_)
            | Answer::StableSince(_)
            | Answer::UndefinedLayout(_)
            | Answer::AnyBorrow(_)
            | Answer::Listed(_)
            | Answer::SharedIf(_)
            | Answer::Holds(_)
            | Answer::Wildcard(_)
            | Answer::CloneEffect(_)
            | Answer::Offsets(_)
            | Answer::Spans(_)
            | Answer::IteratorArgument
            | Answer::ReceiverAdjustment(_)
            | Answer::DisplayReceiver(_)
            | Answer::EnumCast(_)
            | Answer::VolatileRecord(_)
            | Answer::DefaultMethod(_)
            | Answer::SliceBytes(_)
            | Answer::ProjectedBorrow(_)
            | Answer::WrappedPointer(_)
            | Answer::FloatClamp(_)
            | Answer::TraitMethodConflicts(_)
            | Answer::UnsafeOperations(_)
            | Answer::FloatPower(_)
            | Answer::Sizes(_)
            | Answer::DebugAssertionMutations(_)
            | Answer::MapOr(_)
            | Answer::AsciiComparison(_)
            | Answer::AsciiReceiver(_)
            | Answer::BoundedRangeIndex { .. }
            | Answer::SliceDeref(_)
            | Answer::IndexRefutableSlice(_)
            | Answer::FloatComparison(_)
            | Answer::FloatConstValue(_)
            | Answer::MutexAtomicType(_)
            | Answer::Unavailable(_) => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        reasons,
        [
            Some(Skipped::Cycle),
            Some(Skipped::TooDeep),
            Some(Skipped::TooLarge),
            Some(Skipped::Unresolved),
        ]
    );
    Ok(())
}
