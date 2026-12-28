use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

#[test]
fn detects_only_type_parameters_absent_from_the_function() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn unused<T, U>(value: U) { let _ = T::default(); } fn used<T>(value: T) { let _ = value; }",
        Edition::CURRENT,
    );
    let functions = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .collect::<Vec<_>>();
    let first = functions.first().ok_or("missing first function")?;
    let second = functions.get(1).ok_or("missing second function")?;
    let unused = super::check(first.syntax());
    let used = super::check(second.syntax());
    assert_eq!(unused.len(), 0);
    assert_eq!(used.len(), 0);
    Ok(())
}

#[test]
fn reports_one_unused_generic_with_its_declared_parameter() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn unused<T>(value: u8) { let _ = value; }",
        Edition::CURRENT,
    );
    let function = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .next()
        .ok_or("missing function")?;
    assert_eq!(super::check(function.syntax()).len(), 1);
    Ok(())
}

#[test]
fn groups_unused_parameters_and_reads_nested_generic_bounds() -> Result<(), &'static str> {
    let parsed = SourceFile::parse(
        "fn grouped<T, U, V>(value: u8) { let _ = value; } fn bound_use<T, F: Fn() -> Result<T, ()>>(f: F) { let _ = f(); } fn where_only<T>() where T: Default { let _ = 0; }",
        Edition::CURRENT,
    );
    let functions = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::Fn::cast)
        .collect::<Vec<_>>();
    let grouped = functions.first().ok_or("missing grouped function")?;
    let bound_use = functions.get(1).ok_or("missing bound-use function")?;
    let where_only = functions.get(2).ok_or("missing where-only function")?;
    assert_eq!(super::check(grouped.syntax()).len(), 1);
    assert_eq!(super::check(bound_use.syntax()).len(), 0);
    assert_eq!(super::check(where_only.syntax()).len(), 1);
    Ok(())
}
