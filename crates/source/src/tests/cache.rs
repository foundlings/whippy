use std::{fs, path::Path, sync::Arc};

use ra_ap_syntax::Edition;
use super::FactCache;
use crate::{Input, SourceError};

#[test]
fn identical_sources_share_facts_but_edits_and_failures_do_not()
-> Result<(), Box<dyn std::error::Error>> {
    let scratch = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../scratch");
    fs::create_dir_all(&scratch)?;
    let dir = tempfile::tempdir_in(scratch)?;
    let a = dir.path().join("a.rs");
    let b = dir.path().join("b.rs");
    fs::write(&a, "fn same() {}")?;
    fs::write(&b, "fn same() {}")?;
    let inputs = [&a, &b].map(|path| Input {
        path,
        edition: Edition::Edition2015,
    });
    let cache = FactCache::new(|parsed| parsed.text.to_owned());
    let first = cache
        .scan(&inputs)
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?;
    let [left, right] = first.as_slice() else {
        return Err("missing source".into());
    };
    assert!(Arc::ptr_eq(left, right));

    fs::write(&b, "fn gen() {}")?;
    let second = cache.scan(&inputs);
    assert!(
        matches!(second.as_slice(), [Ok(same), Ok(changed)] if Arc::ptr_eq(same, left) && **changed == "fn gen() {}")
    );

    fs::remove_file(&a)?;
    let newer = inputs.map(|input| Input {
        edition: Edition::Edition2024,
        ..input
    });
    assert!(matches!(
        cache.scan(&newer).as_slice(),
        [Err(SourceError::Read(_)), Err(SourceError::Parse { .. })]
    ));
    Ok(())
}
