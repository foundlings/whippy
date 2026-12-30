use super::Site;
use whippy_evidence::{Answer, AsciiReceiver, Fact, Provenance};
use ra_ap_syntax::{AstNode, Edition, SourceFile};

fn reports(expr: &str) -> bool {
    let file = SourceFile::parse(&format!("fn f() {{ let _ = {expr}; }}"), Edition::CURRENT).tree();
    file.syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node, Edition::CURRENT))
        .any(|site| {
            let facts = [Fact {
                ask: site.question(),
                provenance: Provenance::Source,
                answer: Answer::AsciiReceiver(Some(AsciiReceiver {
                    scalar: site.scalar,
                    inferred_parameter: None,
                })),
            }]
            .into_iter()
            .collect();
            site.check(&facts, None, None).is_some()
        })
}

#[test]
fn recognizes_ascii_ranges_and_keeps_other_ranges() {
    assert!(reports("('a'..='z').contains(&character)"));
    assert!(reports("('0'..='9').contains(&character)"));
    assert!(!reports("('a'..='f').contains(&character)"));
    assert!(!reports("('a'..'z').contains(&character)"));
}

#[test]
fn only_complete_ascii_unions_qualify() {
    assert!(reports("assert!(matches!(x, 'a'..='z' | 'A'..='Z'))"));
    assert!(reports(
        "matches!(x, b'A'..=b'F' | b'a'..=b'f' | b'0'..=b'9')"
    ));
    assert!(!reports("matches!(x, 'a'..='z' | 'A'..='Z' | '_')"));
    assert!(!reports("matches!(x, 'a'..='z' if condition)"));
    assert!(!reports("matches!(x, 'A'..='F' | '0'..='9')"));
    assert!(!reports("matches!(x, '0'..=b'9')"));
}

#[test]
fn const_and_runtime_have_distinct_minimum_versions() {
    let file = SourceFile::parse(
        "const C: bool=matches!('1', '0'..='9'); fn f(){matches!('1', '0'..='9');}",
        Edition::CURRENT,
    )
    .tree();
    let sites: Vec<_> = file
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node, Edition::CURRENT))
        .collect();
    assert_eq!(sites.len(), 2);
    for site in sites {
        let facts = [Fact {
            ask: site.question(),
            provenance: Provenance::Source,
            answer: Answer::AsciiReceiver(Some(AsciiReceiver {
                scalar: site.scalar,
                inferred_parameter: None,
            })),
        }]
        .into_iter()
        .collect();
        assert!(site.check(&facts, None, Some((1, 23))).is_none());
        assert_eq!(
            site.check(&facts, Some("1.46"), None).is_some(),
            site.minimum == (1, 24)
        );
        assert!(site.check(&facts, Some("1.47"), None).is_some());
        assert!(site.check(&Default::default(), None, None).is_none());
    }
}
