use super::*;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Provenance};

fn sites(source: &str) -> Vec<Site> {
    let parsed = SourceFile::parse(source, Edition::Edition2024);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect()
}

#[test]
fn lowers_both_read_methods_only_for_direct_path_receivers() -> Result<(), &'static str> {
    let found = sites(
        "fn f(file: std::fs::File, wrapper: Holder) { let mut bytes = Vec::new(); let _ = file.read_to_end(&mut bytes); let mut text = String::new(); let _ = file.read_to_string(&mut text); let _ = wrapper.file.read_to_string(&mut text); let _ = make_file().read_to_string(&mut text); } struct Holder { file: std::fs::File } fn make_file() -> std::fs::File { todo!() }",
    );
    if found.len() != 3 {
        return Err("expected all direct paths and the field access shape");
    }
    let messages: Vec<_> = found.iter().map(|site| site.message).collect();
    assert_eq!(messages[0], "use of `File::read_to_end`");
    assert_eq!(messages[1], "use of `File::read_to_string`");
    Ok(())
}

#[test]
fn requires_worker_confirmation_and_reports_the_whole_call() -> Result<(), &'static str> {
    let found = sites("fn f(file: std::fs::File, out: &mut String) { let _ = file.read_to_string(out); }");
    let site = found.first().ok_or("missing direct read")?;
    let facts = [Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::Holds(true),
    }]
    .into_iter()
    .collect();
    let candidate = site.check(&facts).ok_or("missing confirmed candidate")?;
    assert_eq!(candidate.range, site.range);
    assert_eq!(candidate.message, "use of `File::read_to_string`");
    assert!(site.check(&Facts::default()).is_none());
    Ok(())
}
