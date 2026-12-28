use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Type};

#[test]
fn distinguishes_possible_roots_and_keeps_guards() {
    for (subject, arms, expected) in [
        ("(&b)", "&true if ok => (), &false => (), _ => ()", true),
        ("input", "&true => (), &false => ()", true),
        ("input", "&true => (), _ => ()", false),
        ("input", "&true => (), &false => (), other => ()", false),
    ] {
        let source = format!("fn f() {{ match {subject} {{ {arms} }} }}");
        let file = SourceFile::parse(&source, Edition::Edition2024);
        assert!(file.errors().is_empty());
        let site = file
            .tree()
            .syntax()
            .descendants()
            .find_map(|node| super::ReferenceMatch::lower(&node));
        assert_eq!(site.is_some(), expected, "{source}");
        if let Some(site) = site {
            assert_eq!(site.check(&Facts::default()).is_some(), subject == "(&b)");
            let facts = site
                .question()
                .map(|ask| Fact {
                    ask,
                    answer: Answer::Type(Type::Reference(Box::new(Type::Other))),
                    provenance: Provenance::Source,
                })
                .into_iter()
                .collect();
            assert!(site.check(&facts).is_some());
        }
    }
}
