use ra_ap_syntax::AstNode as _;
use super::Site;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn needs_same_operand_and_complementary_width() {
    let source = SourceFile::parse(
        "fn f(x: u32, y: u32) { let _ = (x << 7) | (x >> (32 - 7)); let _ = (x << 7) | (y >> (32 - 7)); }",
        Edition::Edition2024,
    );
    assert_eq!(
        source
            .tree()
            .syntax()
            .descendants()
            .filter_map(|node| Site::lower(&node))
            .count(),
        1
    );
}

#[test]
fn missing_or_wrong_width_cannot_authorize_a_rotation() -> Result<(), &'static str> {
    use whippy_evidence::{Answer, Constant, Fact, Facts, Provenance, Type};
    let file = SourceFile::parse("fn f() { (x >> 3) | (x << 5) }", Edition::Edition2024).tree();
    let site = file
        .syntax()
        .descendants()
        .find_map(|n| Site::lower(&n))
        .ok_or("missing rotation candidate")?;
    assert!(site.check(&Facts::default()).is_none());
    let facts = |ty: &str| {
        let integer = || Answer::Type(Type::Integer(ty.into()));
        [
            (site.result, integer()),
            (site.operand, integer()),
            (site.left.value, Answer::Constant(Constant::Integer(3))),
            (site.right.value, Answer::Constant(Constant::Integer(5))),
        ]
        .into_iter()
        .map(|(ask, answer)| Fact {
            ask,
            answer,
            provenance: Provenance::Source,
        })
        .collect::<Facts>()
    };
    assert!(site.check(&facts("u16")).is_none());
    assert!(site.check(&facts("usize")).is_none());
    assert_eq!(
        site.check(&facts("u8")).map(|(_, s)| s).as_deref(),
        Some("x.rotate_right(3)")
    );
    Ok(())
}

#[test]
fn calls_and_effectful_macros_are_not_repeatable() {
    let file = SourceFile::parse(
        "macro_rules! next { ($x:expr) => { $x.pop() }; }
        fn f() { let _ = (next!(x) << 5) | (next!(x) >> 3);
            let _ = (read() << 5) | (read() >> 3); }",
        Edition::Edition2024,
    )
    .tree();
    assert!(
        file.syntax()
            .descendants()
            .all(|n| Site::lower(&n).is_none())
    );
}
