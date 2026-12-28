use whippy_levels::priority_conflicts;

#[test]
fn reports_only_an_equal_priority_group_and_lint_with_different_levels()
-> Result<(), whippy_levels::PolicyError> {
    let source = "[package]\nname='sample'\nversion='0.1.0'\n\n[lints.clippy]\nall='warn'\nneedless_return='deny'\nstyle={level='warn',priority=-1}\nneedless_borrow='allow'\n";
    let conflicts = priority_conflicts(source)?;
    assert_eq!(conflicts.len(), 1);
    assert_eq!(
        conflicts.first().map(|conflict| conflict.group.as_str()),
        Some("all")
    );
    assert_eq!(
        conflicts.first().map(|conflict| conflict.lint.as_str()),
        Some("needless_borrow")
    );
    assert_eq!(
        conflicts.first().map(|conflict| conflict.group_range.start),
        source.find("all='warn'")
    );
    assert_eq!(
        conflicts.first().map(|conflict| conflict.lint_range.start),
        source.find("needless_borrow='allow'")
    );
    Ok(())
}

#[test]
fn accepts_lower_group_priority_and_equal_levels() -> Result<(), whippy_levels::PolicyError> {
    let source = "[lints.clippy]\nall={level='warn',priority=-1}\nneedless_return='warn'\nstyle='warn'\nneedless_borrow='warn'\n";
    assert!(priority_conflicts(source)?.is_empty());
    Ok(())
}

#[test]
fn checks_workspace_tables_without_crossing_into_package_tables()
-> Result<(), whippy_levels::PolicyError> {
    let source = "[workspace.lints.clippy]\nall='warn'\nneedless_return='deny'\n";
    let conflicts = priority_conflicts(source)?;
    assert_eq!(conflicts.len(), 1);
    assert_eq!(
        conflicts.first().map(|conflict| conflict.group.as_str()),
        Some("all")
    );
    Ok(())
}

#[test]
fn conflict_is_the_last_in_source_order() -> Result<(), whippy_levels::PolicyError> {
    let source = "[lints.clippy]\nall='warn'\nneedless_borrow='allow'\nneedless_return='deny'\n";
    let conflicts = priority_conflicts(source)?;
    assert_eq!(conflicts.len(), 1);
    assert_eq!(
        conflicts.first().map(|c| c.lint.as_str()),
        Some("needless_return")
    );
    let source = "[lints.clippy]\nall={level='warn',priority=-1}\nneedless_return='deny'\nstyle='warn'\nneedless_borrow='warn'\n";
    let conflicts = priority_conflicts(source)?;
    assert_eq!(conflicts.len(), 1);
    assert_eq!(conflicts.first().map(|c| c.group.as_str()), Some("style"));
    assert_eq!(
        conflicts.first().map(|c| c.lint.as_str()),
        Some("needless_return")
    );
    Ok(())
}

#[test]
fn source_ranges_cover_quoted_keys_and_dotted_tables() -> Result<(), whippy_levels::PolicyError> {
    let source = "lints.clippy.'all' = 'warn'\nlints.clippy.needless_borrow='deny'\n";
    let conflicts = priority_conflicts(source)?;
    assert_eq!(conflicts.len(), 1);
    assert_eq!(
        conflicts
            .first()
            .and_then(|c| source.get(c.group_range.clone())),
        Some("'all'")
    );
    assert_eq!(
        conflicts
            .first()
            .and_then(|c| source.get(c.lint_range.clone())),
        Some("needless_borrow")
    );
    Ok(())
}
