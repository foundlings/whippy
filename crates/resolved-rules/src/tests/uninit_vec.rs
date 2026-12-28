use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, InitTarget, Provenance, Want};

fn accepted(body: &str, validity: Option<bool>) -> bool {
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
        .filter_map(|ask| {
            let answer = if ask.want == Want::RequiresInitialization(InitTarget::VectorElement) {
                Answer::Holds(validity?)
            } else if matches!(ask.want, Want::StandardItem(_)) {
                Answer::Holds(true)
            } else {
                return None;
            };
            Some(Fact {
                ask,
                provenance: Provenance::Source,
                answer,
            })
        })
        .collect::<Facts>();
    site.check(&facts).is_some()
}

#[test]
fn recognizes_positive_and_rejects_nearby_negative() {
    let required = r"let mut x: Vec<u8> = Vec::with_capacity(2); unsafe { x.set_len(2); }";
    let permitted =
        r"let mut x: Vec<MaybeUninit<u8>> = Vec::with_capacity(2); unsafe { x.set_len(2); }";
    assert!(accepted(required, Some(true)));
    assert!(!accepted(permitted, Some(false)));
    assert!(!accepted(required, None));
    assert!(!accepted(required, Some(false)));
}
