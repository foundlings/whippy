use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

#[test]
fn requires_result_identity_for_a_named_alias() {
    let tree = SourceFile::parse(
        "pub async fn receive() -> (Received) { loop {} }",
        Edition::CURRENT,
    )
    .tree();
    let site = tree.syntax().descendants().find_map(|node| {
        let function = ast::Fn::cast(node)?;
        super::Return::lower(&function, crate::item_span(function.syntax())?)
    });
    assert!(site.is_some());
    if let Some(site) = site {
        assert_eq!(
            tree.syntax().text().slice(site.written_type).to_string(),
            "Received"
        );
        assert!(site.check(&Facts::default()).is_none());
        let facts = [Fact {
            ask: site.question(),
            answer: Answer::Holds(true),
            provenance: Provenance::Source,
        }]
        .into_iter()
        .collect();
        assert!(site.check(&facts).is_some());
    }
}
