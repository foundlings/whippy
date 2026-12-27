use super::Operation;
use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn asks_only_about_matching_path_operands() {
    let source = SourceFile::parse(
        "fn compare() {
            let _ = (x) == x;
            let _ = constants::LIMIT == constants :: LIMIT;
            let _ = constants::LEFT == constants::RIGHT;
            let _ = x == y;
            let _ = x + x;
            let _ = call() == call();
            let _ = pair.first == pair.second;
        }
        #[test]
        fn test_function() { let _ = x == x; }",
        Edition::Edition2024,
    )
    .tree();
    let found = source
        .syntax()
        .descendants()
        .filter_map(|node| Operation::lower(&node).map(|_| node.text().to_string()))
        .collect::<Vec<_>>();
    assert_eq!(
        found,
        ["(x) == x", "constants::LIMIT == constants :: LIMIT"]
    );
}
