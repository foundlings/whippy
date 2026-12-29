use std::{fs, path::Path};
use ra_ap_syntax::{AstNode, Edition};
use super::{Input, SourceError, scan};

type TestResult = Result<(), Box<dyn std::error::Error>>;

fn fixture() -> std::io::Result<tempfile::TempDir> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    tempfile::tempdir_in(scratch)
}

#[test]
fn diagnostics_keep_input_positions_and_valid_neighbors() -> TestResult {
    let dir = fixture()?;
    let valid = dir.path().join("good.rs");
    let invalid = dir.path().join("bad.rs");
    let missing = dir.path().join("absent.rs");
    let binary = dir.path().join("binary.rs");
    fs::write(&valid, "fn good() {}")?;
    fs::write(&invalid, "fn broken( {")?;
    fs::write(&binary, [0xff_u8])?;
    let inputs = [&missing, &valid, &invalid, &binary].map(|path| Input {
        path,
        edition: Edition::Edition2024,
    });
    let results = scan(&inputs, |parsed| parsed.file.syntax().to_string());
    assert!(matches!(results.as_slice(), [
        Err(SourceError::Read(missing)), Ok(text), Err(SourceError::Parse {text: bad, ..}), Err(SourceError::Read(binary))
    ] if missing.kind() == std::io::ErrorKind::NotFound && text == "fn good() {}" && bad == "fn broken( {" && binary.kind() == std::io::ErrorKind::InvalidData));
    Ok(())
}

#[test]
fn syntax_identity_requires_content_and_edition() -> TestResult {
    let dir = fixture()?;
    let path = dir.path().join("source.rs");
    fs::write(&path, "fn same() {}")?;
    let inputs = [Edition::Edition2015, Edition::Edition2024].map(|edition| Input {
        path: &path,
        edition,
    });
    let keys = scan(&inputs, |parsed| parsed.key)
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
    assert!(
        matches!(keys.as_slice(), [old, new] if old != new && old.content == new.content && old.content == blake3::hash(b"fn same() {}"))
    );
    fs::write(&path, "fn gen() {}")?;
    let edited = scan(&inputs, |parsed| parsed.key);
    assert!(
        matches!(edited.as_slice(), [Ok(previous), Err(SourceError::Parse { .. })] if previous.content == blake3::hash(b"fn gen() {}"))
    );
    Ok(())
}

#[test]
fn ergonomic_async_closure_preserves_written_tokens_and_offsets() -> TestResult {
    let dir = fixture()?;
    let path = dir.path().join("source.rs");
    let source = "#![feature(ergonomic_clones)]\nfn check() {\n    let text = \"é\";\n    macro_call!(async use || 0);\n    let _ = (async /* capture */ use || text.len())();\n}\n";
    fs::write(&path, source)?;
    let inputs = [Input {
        path: &path,
        edition: Edition::Edition2024,
    }];
    let results = scan(&inputs, |parsed| {
        use ra_ap_syntax::{SyntaxKind, ast};
        let syntax = parsed.file.syntax();
        let capture = syntax.descendants().find_map(|node| {
            let closure = ast::ClosureExpr::cast(node)?;
            closure
                .syntax()
                .children_with_tokens()
                .filter_map(ra_ap_syntax::NodeOrToken::into_token)
                .find(|token| token.kind() == SyntaxKind::USE_KW)
                .map(|token| {
                    (
                        usize::from(token.text_range().start()),
                        token.text().to_owned(),
                    )
                })
        });
        (syntax.to_string(), capture)
    });
    assert!(
        matches!(results.as_slice(), [Ok((written, Some((offset, token))))]
        if written == source && Some(*offset) == source.rfind("use ||") && token == "use"),
        "{results:?}"
    );
    Ok(())
}

#[test]
fn ergonomic_async_closure_does_not_hide_invalid_syntax() -> TestResult {
    let dir = fixture()?;
    let path = dir.path().join("source.rs");
    let inputs = [Input {
        path: &path,
        edition: Edition::Edition2024,
    }];
    for source in [
        "fn invalid() { let _ = async use |; }",
        "fn invalid() { let _ = async use || ; }",
        "fn invalid() { let _ = async use move || 0; }",
        "fn invalid() { let _ = async use || 0; let closing = ; }",
    ] {
        fs::write(&path, source)?;
        let results = scan(&inputs, |_| ());
        assert!(
            matches!(results.as_slice(), [Err(SourceError::Parse { text, .. })] if text == source)
        );
    }
    Ok(())
}
