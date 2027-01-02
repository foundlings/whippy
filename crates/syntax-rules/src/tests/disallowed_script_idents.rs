#![allow(clippy::unwrap_used)]
use ra_ap_syntax::{AstNode, Edition, SourceFile, SyntaxKind};

use super::Identifiers;

fn diagnostics(source: &str) -> Vec<(String, String)> {
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let mut identifiers = Identifiers::default();
    tree.syntax()
        .descendants_with_tokens()
        .filter_map(|element| element.into_token())
        .filter(|token| token.kind() == SyntaxKind::IDENT)
        .filter_map(|token| {
            identifiers
                .observe(&token)
                .map(|(_, message)| (token.text().to_string(), message))
        })
        .collect()
}

#[test]
fn reports_each_disallowed_script_identifier_once_per_file() {
    let found = diagnostics("fn привет() { let カタカナ = 1; let _ = (привет(), カタカナ); }");
    assert_eq!(found.len(), 2);
    assert_eq!(found.first().unwrap().0, "привет");
    assert!(found.first().unwrap().1.contains("Cyrillic"));
    assert_eq!(found.last().unwrap().0, "カタカナ");
    assert!(found.last().unwrap().1.contains("Katakana"));
}

#[test]
fn allows_latin_ascii_and_ignores_string_contents() {
    assert!(diagnostics("fn résumé() { let ascii_name = \"привет カタカナ\"; }").is_empty());
}

#[test]
fn accepts_raw_identifiers_and_deduplicates_normalized_spellings() {
    let found = diagnostics("fn r#привет() { let _ = привет(); }");
    assert_eq!(found.len(), 1);
    assert_eq!(found.first().unwrap().0, "r#привет");
}
