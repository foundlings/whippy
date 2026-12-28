use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Origin, Provenance, Type, Want};

fn accepted(body: &str, element: Type) -> bool {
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
                Answer::Type(Type::Adt {
                    origin: Origin::Builtin,
                    path: "vec::Vec".to_owned(),
                    arguments: vec![element.clone()],
                })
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
        r###"let mut x: Vec<u8> = Vec::with_capacity(2); unsafe { x.set_len(2); }"###,
        Type::Integer("u8".to_owned()),
    ));
    assert!(!accepted(
        r###"let mut x: Vec<MaybeUninit<u8>> = Vec::with_capacity(2); unsafe { x.set_len(2); }"###,
        Type::Adt {
            origin: Origin::Builtin,
            path: "mem::maybe_uninit::MaybeUninit".to_owned(),
            arguments: vec![Type::Integer("u8".to_owned())],
        },
    ));
}
