use crate::{Reference, endian_bytes};
use ra_ap_syntax::{AstNode, Edition, SourceFile, TextRange, TextSize};
use whippy_evidence::{Answer, Fact, Facts, Provenance};

fn reference(source: &str, text: &str) -> Option<Reference> {
    let file = SourceFile::parse(source, Edition::CURRENT).tree();
    file.syntax()
        .descendants()
        .filter(|node| node.text() == text)
        .find_map(|node| Reference::lower(&node))
}

fn facts(reference: &Reference, path: Option<&str>) -> Facts {
    [Fact {
        ask: reference.ask(),
        provenance: Provenance::Source,
        answer: Answer::Listed(path.map(str::to_owned)),
    }]
    .into_iter()
    .collect()
}

#[test]
fn reports_only_resolved_builtin_byte_methods_at_the_name() -> Result<(), Box<dyn std::error::Error>>
{
    let source = "fn f(value: u32) { let _ = value.to_be_bytes(); let _ = u32::from_be_bytes([0; 4]); let _ = u32::to_be_bytes; }";
    for (text, path) in [
        ("value.to_be_bytes()", "u32::to_be_bytes"),
        ("u32::from_be_bytes", "u32::from_be_bytes"),
        ("u32::to_be_bytes", "u32::to_be_bytes"),
    ] {
        let reference = reference(source, text).ok_or("reference not found")?;
        let candidate = endian_bytes::check(&reference, &facts(&reference, Some(path)))
            .ok_or("builtin byte method was not selected")?;
        let name = if text.starts_with("value.") {
            "to_be_bytes"
        } else {
            text.rsplit("::").next().ok_or("missing name")?
        };
        let expression_start = source.find(text).ok_or("missing source expression")?;
        let name_start = expression_start
            .checked_add(text.rfind(name).ok_or("missing source name")?)
            .ok_or("source offset overflow")?;
        let start = u32::try_from(name_start)?;
        let length = u32::try_from(name.len())?;
        assert_eq!(
            candidate.range,
            TextRange::new(
                TextSize::from(start),
                TextSize::from(start.checked_add(length).ok_or("source end overflow")?)
            )
        );
    }
    let custom = reference(source, "u32::to_be_bytes").ok_or("reference not found")?;
    assert!(endian_bytes::check(&custom, &facts(&custom, None)).is_none());
    Ok(())
}

#[test]
fn recognizes_extended_float_byte_paths_without_weakening_resolution_guards()
-> Result<(), Box<dyn std::error::Error>> {
    for primitive in ["f16", "f128"] {
        for method in [
            "to_be_bytes",
            "from_be_bytes",
            "to_le_bytes",
            "from_le_bytes",
            "to_ne_bytes",
            "from_ne_bytes",
        ] {
            let path = format!("{primitive}::{method}");
            assert!(endian_bytes::method_paths().contains(&path));
            let expression = if method.starts_with("to_") {
                format!("value.{method}()")
            } else {
                path.clone()
            };
            let source = format!("fn f(value: {primitive}) {{ let _ = {expression}; }}");
            let reference = reference(&source, &expression).ok_or("reference not found")?;
            assert!(endian_bytes::check(&reference, &facts(&reference, Some(&path))).is_some());
            let custom = format!("custom::{method}");
            assert!(endian_bytes::check(&reference, &facts(&reference, Some(&custom))).is_none());
            assert!(endian_bytes::check(&reference, &facts(&reference, None)).is_none());
        }
    }
    Ok(())
}
