use ra_ap_syntax::AstNode as _;
use super::check;
use ra_ap_syntax::{Edition, SourceFile};

#[test]
fn finds_references_on_binary_operands() {
    let source = SourceFile::parse(
        "fn f() { let _ = &1 - &2; let _ = 1 - 2; }",
        Edition::CURRENT,
    );
    let candidates = source
        .tree()
        .syntax()
        .descendants()
        .flat_map(|node| check(&node))
        .collect::<Vec<_>>();
    assert_eq!(candidates.len(), 1);
}

#[test]
fn asks_about_right_borrows_on_supported_operators() -> Result<(), &'static str> {
    let text = "fn f(left: i32, right: i32) {\n\
        let _ = left + &right;\n\
        let _ = left * &right;\n\
        let _ = left & &right;\n\
        let _ = left - &right;\n\
        let _ = &left + &right;\n\
        let _ = left + &mut right;\n\
        let _ = left + &wrapped!(right);\n\
    }";
    let tree = SourceFile::parse(text, Edition::CURRENT).tree();
    let sites = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::TypedSite::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 3);
    for site in sites {
        let ask = site.question();
        assert_eq!(ask.want, whippy_evidence::Want::OperatorReference);
        let facts = whippy_evidence::Facts::from_iter([whippy_evidence::Fact {
            ask,
            provenance: whippy_evidence::Provenance::Source,
            answer: whippy_evidence::Answer::Holds(true),
        }]);
        assert!(site.check(&facts).is_some());
        let start = usize::try_from(ask.span.start).map_err(|_| "invalid span")?;
        let Some(source) = text.get(start..) else {
            return Err("invalid source range");
        };
        assert!(
            source.starts_with("left + &right")
                || source.starts_with("left * &right")
                || source.starts_with("left & &right")
        );
    }
    Ok(())
}
