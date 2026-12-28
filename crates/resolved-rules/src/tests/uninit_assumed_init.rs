use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Origin, Provenance, Type, Want};

fn accepted(body: &str, result: Type) -> bool {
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
            answer: if ask.want == Want::Type {
                Answer::Type(result.clone())
            } else {
                Answer::Holds(true)
            },
        })
        .collect::<Facts>();
    site.check(&facts).is_some()
}

#[test]
fn recognizes_positive_and_rejects_nearby_negative() {
    assert!(accepted(
        r###"MaybeUninit::<String>::uninit().assume_init()"###,
        Type::Adt {
            origin: Origin::Builtin,
            path: "string::String".to_owned(),
            arguments: Vec::new(),
        },
    ));
    assert!(!accepted(
        r###"MaybeUninit::<MaybeUninit<u8>>::uninit().assume_init()"###,
        Type::Adt {
            origin: Origin::Builtin,
            path: "mem::maybe_uninit::MaybeUninit".to_owned(),
            arguments: vec![Type::Integer("u8".to_owned())],
        },
    ));
}
