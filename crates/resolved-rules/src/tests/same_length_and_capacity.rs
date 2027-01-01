use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Definition, Fact, Facts, Origin, Owner, Provenance, Want};

#[test]
fn lowers_only_matching_simple_lengths_and_capacities() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn f(p: *mut u8, n: usize) { unsafe { let _ = Bytes::from_raw_parts(p, n, n); let _ = String::from_raw_parts(p, 4, 4); let _ = Vec::from_raw_parts(p, n + 1, n + 1); let _ = Vec::from_raw_parts(p, n, other); let _ = Vec::from_raw_parts(p, next(), next()); let _ = Local::from_raw_parts(p, n, n); } }",
        Edition::Edition2024,
    );
    if !parsed.errors().is_empty() {
        return Err("source did not parse");
    }
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::CallExpr::cast)
        .filter_map(|call| super::Site::lower(call.syntax()))
        .collect();
    assert_eq!(sites.len(), 4);
    assert!(sites.iter().all(|site| site.ask().want == Want::Definition));
    Ok(())
}

#[test]
fn requires_builtin_definition_evidence_and_uses_type_specific_messages() -> Result<(), &'static str>
{
    let parsed = SourceFile::parse(
        "fn f(p: *mut u8, n: usize) { unsafe { let _ = Bytes::from_raw_parts(p, n, n); let _ = String::from_raw_parts(p, n, n); } }",
        Edition::Edition2024,
    );
    if !parsed.errors().is_empty() {
        return Err("source did not parse");
    }
    let sites: Vec<_> = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::CallExpr::cast)
        .filter_map(|call| super::Site::lower(call.syntax()))
        .collect();
    let vector = sites.first().ok_or("expected vector constructor")?;
    assert!(vector.check(&Facts::default()).is_none());
    let vector_facts = [Fact {
        ask: vector.ask(),
        provenance: Provenance::Source,
        answer: Answer::Definition(Definition::Method {
            owner: Owner::Inherent {
                origin: Origin::Builtin,
                path: "vec::Vec".to_owned(),
            },
            name: "from_raw_parts".to_owned(),
        }),
    }]
    .into_iter()
    .collect();
    let finding = vector
        .check(&vector_facts)
        .ok_or("expected vector diagnostic")?;
    assert_eq!(
        finding.message,
        "usage of `Vec::from_raw_parts` with the same expression for length and capacity"
    );

    let string = sites.get(1).ok_or("expected string constructor")?;
    let string_facts = [Fact {
        ask: string.ask(),
        provenance: Provenance::Source,
        answer: Answer::Definition(Definition::Method {
            owner: Owner::Inherent {
                origin: Origin::Builtin,
                path: "string::String".to_owned(),
            },
            name: "from_raw_parts".to_owned(),
        }),
    }]
    .into_iter()
    .collect();
    let finding = string
        .check(&string_facts)
        .ok_or("expected string diagnostic")?;
    assert_eq!(
        finding.message,
        "usage of `String::from_raw_parts` with the same expression for length and capacity"
    );
    Ok(())
}

#[test]
fn rejects_non_builtin_definition_evidence() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn f(p: *mut u8, n: usize) { unsafe { let _ = Local::from_raw_parts(p, n, n); } }",
        Edition::Edition2024,
    );
    if !parsed.errors().is_empty() {
        return Err("source did not parse");
    }
    let call = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(ast::CallExpr::cast)
        .ok_or("expected call")?;
    let site = super::Site::lower(call.syntax()).ok_or("expected syntactic site")?;
    let facts = [Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::Definition(Definition::Method {
            owner: Owner::Inherent {
                origin: Origin::Local,
                path: "Local".to_owned(),
            },
            name: "from_raw_parts".to_owned(),
        }),
    }]
    .into_iter()
    .collect();
    assert!(site.check(&facts).is_none());
    Ok(())
}
