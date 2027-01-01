use super::Site;
use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Fact, Facts, Provenance, Want};

#[test]
fn lowers_only_rooted_string_literals_and_edits_the_literal() -> Result<(), &'static str> {
    let source = SourceFile::parse(
        r#"macro_rules! m { ($path:expr) => { $path.push("/macro"); } } fn f() { path.push("/cache"); path.push(r"///tmp"); path.push("/"); path.push("tmp"); let value = "/tmp"; path.push(value); m!(path); }"#,
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| Site::lower(&node))
        .collect::<Vec<_>>();
    if sites.len() != 3 {
        return Err("expected three rooted literal sites");
    }
    if sites
        .iter()
        .any(|site| site.ask().want != Want::PathBufferPush)
    {
        return Err("site asks for the wrong evidence");
    }
    for (site, expected) in sites.iter().zip(["\"cache\"", "\"tmp\"", "\"\""]) {
        let facts: Facts = [Fact {
            ask: site.ask(),
            provenance: Provenance::Source,
            answer: Answer::Holds(true),
        }]
        .into_iter()
        .collect();
        let (_, edit) = site.check(&facts).ok_or("missing confirmed edit")?;
        if edit.replacement != expected || edit.range != site.range {
            return Err("edit did not replace only the rooted literal");
        }
    }
    Ok(())
}

#[test]
fn requires_positive_pathbuf_evidence() -> Result<(), &'static str> {
    let source = SourceFile::parse("fn f() { path.push(\"/cache\"); }", Edition::Edition2024);
    let site = source
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
        .ok_or("missing literal site")?;
    if site.check(&Facts::default()).is_some() {
        return Err("reported without resolution evidence");
    }
    let facts: Facts = [Fact {
        ask: site.ask(),
        provenance: Provenance::Source,
        answer: Answer::Holds(false),
    }]
    .into_iter()
    .collect();
    if site.check(&facts).is_some() {
        return Err("reported a non-PathBuf method");
    }
    Ok(())
}
