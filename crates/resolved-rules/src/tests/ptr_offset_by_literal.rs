use ra_ap_syntax::{AstNode, Edition, SourceFile};

#[test]
fn authored_positive_and_negative_literal_controls_include_exact_edits() -> Result<(), &'static str>
{
    let source = "fn f() { unsafe { let _ = p.offset(5); let _ = p.offset(-5isize); } }";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let calls = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .collect::<Vec<_>>();
    if calls.len() != 2 {
        return Err("expected two written literal offset sites");
    }
    if calls.iter().any(|(site, _)| site.range.is_empty()) {
        return Err("expected call-level lint spans");
    }
    let first = calls.first().ok_or("missing positive site")?;
    let first_edits = first.1.as_ref().ok_or("missing positive edits")?;
    if first_edits.changes.len() != 2
        || first_edits
            .changes
            .first()
            .map(|edit| edit.replacement.as_str())
            != Some("add")
        || first_edits
            .changes
            .get(1)
            .map(|edit| edit.replacement.as_str())
            != Some("5")
    {
        return Err("positive offset should replace method and preserve magnitude");
    }
    let second = calls.get(1).ok_or("missing negative site")?;
    let second_edits = second.1.as_ref().ok_or("missing negative edits")?;
    if second_edits.changes.len() != 2
        || second_edits
            .changes
            .first()
            .map(|edit| edit.replacement.as_str())
            != Some("sub")
        || second_edits
            .changes
            .get(1)
            .map(|edit| edit.replacement.as_str())
            != Some("5")
    {
        return Err("negative suffix should become a magnitude and sub method");
    }
    Ok(())
}

#[test]
fn authored_zero_control_removes_the_complete_call_suffix() -> Result<(), &'static str> {
    let source = "fn f() { unsafe { let _ = p.wrapping_offset(-0); } }";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let (site, edits) = tree
        .syntax()
        .descendants()
        .find_map(|node| super::lower(&node))
        .ok_or("expected zero literal offset site")?;
    let edit = edits.ok_or("expected zero removal edit")?;
    let range_text = tree
        .syntax()
        .text()
        .slice(edit.changes.first().ok_or("missing removal")?.range)
        .to_string();
    if !range_text.starts_with(".wrapping_offset") || !site.range.contains_range(edit.call) {
        return Err("zero edit should remove the full call suffix inside the diagnostic");
    }
    if edit
        .changes
        .first()
        .map(|change| change.replacement.as_str())
        != Some("")
    {
        return Err("zero edit should replace the suffix with empty text");
    }
    Ok(())
}

#[test]
fn authored_parentheses_suffixes_wrapping_and_underscore_controls() -> Result<(), &'static str> {
    let source = "fn f() { unsafe { let _ = p.offset(-(5)); let _ = p.wrapping_offset(5isize); let _ = p.wrapping_offset(-5isize); let _ = p.offset(5_0__isize); } }";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let calls = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .collect::<Vec<_>>();
    let expected = [
        ("sub", "5"),
        ("wrapping_add", "5"),
        ("wrapping_sub", "5"),
        ("add", "5_0"),
    ];
    if calls.len() != expected.len() {
        return Err("expected four parenthesized and suffixed literal sites");
    }
    for ((_, edit), (method, magnitude)) in calls.iter().zip(expected) {
        let changes = &edit.as_ref().ok_or("missing nonzero edits")?.changes;
        if changes.len() != 2
            || changes.first().map(|change| change.replacement.as_str()) != Some(method)
            || changes.get(1).map(|change| change.replacement.as_str()) != Some(magnitude)
        {
            return Err("offset method and magnitude edits should match the written literal");
        }
    }
    Ok(())
}

#[test]
fn authored_comment_control_keeps_the_diagnostic_without_a_lossy_edit() -> Result<(), &'static str>
{
    let source =
        "fn f() { unsafe { let _ = p.offset((/* keep */ 5)); let _ = p.offset(/* keep */ 0); } }";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let calls = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .collect::<Vec<_>>();
    if calls.len() != 2
        || calls
            .iter()
            .any(|(_, edit)| edit.as_ref().is_none_or(|edit| !edit.changes.is_empty()))
    {
        return Err("comment-bearing replacements should be diagnostic only");
    }
    Ok(())
}

#[test]
fn authored_msrv_control_uses_the_pointer_add_boundary() -> Result<(), &'static str> {
    let source = "#[clippy::msrv = \"1.25\"] fn old() { let _ = p.offset(5); } #[clippy::msrv = \"1.26\"] fn supported() { let _ = p.offset(5); }";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let sites = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .collect::<Vec<_>>();
    if sites.len() != 2 {
        return Err("expected both explicit MSRV sites before availability filtering");
    }
    let old = sites.first().ok_or("missing 1.25 site")?.0;
    let supported = sites.get(1).ok_or("missing 1.26 site")?.0;
    if old.available(None, None) || !supported.available(None, None) {
        return Err("1.26 should be the minimum supported pointer offset MSRV");
    }
    Ok(())
}

#[test]
fn authored_exclusions_reject_variables_and_custom_methods() -> Result<(), &'static str> {
    let source = "fn f() { let _ = p.offset(amount); let _ = custom.offset(5); }";
    let tree = SourceFile::parse(source, Edition::Edition2024).tree();
    let sites = tree
        .syntax()
        .descendants()
        .filter_map(|node| super::lower(&node))
        .collect::<Vec<_>>();
    if sites.len() != 1 {
        return Err("only the written literal call should require typed evidence");
    }
    if sites.first().map(|(site, _)| site.question().want)
        != Some(whippy_evidence::Want::PointerCheck(
            whippy_evidence::PointerCheck::PointerOffsetLiteral,
        ))
    {
        return Err("literal calls should use the typed pointer evidence seam");
    }
    Ok(())
}
