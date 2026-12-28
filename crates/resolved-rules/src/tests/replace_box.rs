use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Origin, Provenance, StandardItem, Type, Want};

fn accepted(body: &str, box_constructor: bool) -> bool {
    let source = format!("fn check(mut x: String) {{ {body} }}");
    let site = SourceFile::parse(&source, Edition::CURRENT)
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| super::lower(&node));
    let Some(site) = site else {
        return false;
    };
    let facts = site
        .asks()
        .map(|ask| Fact {
            ask,
            provenance: Provenance::Source,
            answer: match ask.want {
                Want::Type => Answer::Type(Type::Adt {
                    origin: Origin::Builtin,
                    path: "boxed::Box".to_owned(),
                    arguments: vec![Type::Adt {
                        origin: Origin::Builtin,
                        path: "string::String".to_owned(),
                        arguments: Vec::new(),
                    }],
                }),
                Want::StandardItem(StandardItem::BoxNew) => Answer::Holds(box_constructor),
                _ => Answer::Holds(true),
            },
        })
        .collect::<Facts>();
    site.check(&facts).is_some()
}

#[test]
fn recognizes_positive_and_rejects_nearby_negative() {
    assert!(accepted(r###"*x = Box::new(String::new());"###, true));
    assert!(accepted(r###"x = Box::new(String::new());"###, true));
    assert!(accepted(r###"x = Default::default();"###, false));
    assert!(accepted(r###"x = Box::default();"###, false));
    assert!(!accepted(r###"x = String::new();"###, false));
    assert!(!accepted(
        r###"let previous = x; x = Box::new(String::new());"###,
        true,
    ));
    assert!(!accepted(
        r###"let late: Box<String>; late = Default::default();"###,
        false,
    ));
    assert!(!accepted(r###"*x = Box::new([1; 2]);"###, true));
}
