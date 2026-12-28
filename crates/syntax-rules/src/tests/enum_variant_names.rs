use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn checks_threshold_and_word_affixes() {
    let file = SourceFile::parse(
        "enum Color { ColorBlue, DeepColor, Pale } enum Key { BadOne, BadTwo, BadThree } enum Small { SmallOne, SmallTwo } enum Letter { _NameUp, _NameDown, _NameIn }",
        Edition::Edition2024,
    );
    let tree = file.tree();
    let mut findings = Vec::new();
    for node in tree.syntax().descendants() {
        super::check(&node, &mut findings);
    }
    let ranges: Vec<_> = findings
        .iter()
        .map(|result| tree.syntax().text().slice(result.range).to_string())
        .collect();
    assert_eq!(
        ranges,
        [
            "ColorBlue",
            "DeepColor",
            "enum Key { BadOne, BadTwo, BadThree }",
            "enum Letter { _NameUp, _NameDown, _NameIn }"
        ]
    );
}
