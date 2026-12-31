use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Provenance, Type};

fn reports(source: &str, standard_holds: bool, input: &str, output: Option<&str>) -> Option<bool> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))?;
    let mut asks = site.asks();
    let standard = asks.next()?;
    let argument = asks.next()?;
    let mut facts = vec![
        Fact {
            ask: standard,
            answer: Answer::Holds(standard_holds),
            provenance: Provenance::Source,
        },
        Fact {
            ask: argument,
            answer: Answer::Type(Type::Integer(input.to_owned())),
            provenance: Provenance::Source,
        },
    ];
    if let Some(output) = output {
        let result = asks.next()?;
        facts.push(Fact {
            ask: result,
            answer: Answer::Type(Type::Integer(output.to_owned())),
            provenance: Provenance::Source,
        });
    }
    assert!(asks.next().is_none());
    Some(site.check(&facts.into_iter().collect()).is_some())
}

#[test]
fn retains_direct_try_from_behavior_without_an_output_question() {
    assert_eq!(
        reports(
            "fn f(x: u32) { let _ = u64::try_from(x); }",
            true,
            "u32",
            None
        ),
        Some(true)
    );
    assert_eq!(
        reports(
            "fn f(x: u128) { let _ = u64::try_from(x); }",
            true,
            "u128",
            None
        ),
        Some(false)
    );
    assert_eq!(
        reports(
            "fn f(x: u32) { let _ = u64::try_from(x); }",
            false,
            "u32",
            None
        ),
        Some(false)
    );
}

#[test]
fn recognizes_methods_associated_calls_and_qualified_traits() {
    assert_eq!(
        reports(
            "fn f(x: u32) { let _: u64 = x.try_into().unwrap(); }",
            true,
            "u32",
            Some("u64")
        ),
        Some(true)
    );
    assert_eq!(
        reports(
            "fn f(x: u32) { let _: u64 = x.try_into().expect(\"ok\"); }",
            true,
            "u32",
            Some("u64")
        ),
        Some(true)
    );
    assert_eq!(
        reports(
            "fn f(x: u32) { let _: i64 = i64::try_from(x).unwrap(); }",
            true,
            "u32",
            None
        ),
        Some(true)
    );
    assert_eq!(
        reports(
            "fn f(x: u16) { let _: i32 = u16::try_into(x).unwrap(); }",
            true,
            "u16",
            Some("i32")
        ),
        Some(true)
    );
    assert_eq!(
        reports(
            "fn f(x: u16) { let _ = <i32 as TryFrom<u16>>::try_from(x).unwrap(); }",
            true,
            "u16",
            Some("i32")
        ),
        Some(true)
    );
    assert_eq!(
        reports(
            "fn f(x: u16) { let _ = <u16 as TryInto<i32>>::try_into(x).unwrap(); }",
            true,
            "u16",
            Some("i32")
        ),
        Some(true)
    );
}

#[test]
fn requires_standard_proof_and_safe_integer_widening() {
    assert_eq!(
        reports(
            "fn f(x: u32) { let _: u64 = x.try_into().unwrap(); }",
            false,
            "u32",
            Some("u64")
        ),
        Some(false)
    );
    assert_eq!(
        reports(
            "fn f(x: u64) { let _: u32 = x.try_into().unwrap(); }",
            true,
            "u64",
            Some("u32")
        ),
        Some(false)
    );
    assert_eq!(
        reports(
            "fn f(x: i32) { let _: i64 = x.try_into().unwrap(); }",
            true,
            "i32",
            Some("i64")
        ),
        Some(true)
    );
    assert_eq!(
        reports(
            "fn f(x: i32) { let _: u32 = x.try_into().unwrap(); }",
            true,
            "i32",
            Some("u32")
        ),
        Some(false)
    );
}
