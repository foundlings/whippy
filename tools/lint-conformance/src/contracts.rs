//! Exercise the production loader with deliberately incompatible test packs.
use super::{admit, Failure, Rejection};
use std::io::Write;
use std::path::Path;
use whippy_lint_api::{Baseline, Scope};
use whippy_lint_host::{Error, Rule};

#[expect(
    unsafe_code,
    reason = "Exercise the old admission policy on a trusted test pack"
)]
pub(super) fn check(pack: &Path, directory: &Path) -> Result<(), Failure> {
    // SAFETY: the conformance driver supplies only the synthetic local cdylib.
    let library = unsafe { libloading::Library::new(pack) }?;
    assert_eq!(admit(&library, 0).err(), Some(Rejection::Capability));
    writeln!(std::io::stdout(), "old host rejected required contract")?;
    let load = |name: &str| whippy_lint_host::load(&directory.join(name), &directory.join("root"));
    let rules = load("valid.json")?;
    let [first, second] = rules.as_slice() else {
        return Err("expected both rules".into());
    };
    verify_identity(first, second);
    verify(
        first,
        Scope::File,
        Baseline::Eligible,
        1,
        "pack::first",
        "demo::style",
        &["path", "source"],
    )?;
    verify(
        second,
        Scope::Workspace,
        Baseline::Protected,
        2,
        "pack::second",
        "demo::correctness",
        &["workspace"],
    )?;
    assert!(matches!(
        second.scan("a.rs", "", ""),
        Err(Error::UnsupportedScope {
            scope: Scope::Workspace
        })
    ));
    let alone = load("alone.json")?;
    let [one] = alone.as_slice() else {
        return Err("expected only selected rule".into());
    };
    assert_eq!(one.id, second.id);
    assert_eq!(one.inputs, second.inputs);
    assert!(matches!(
        load("missing.json"),
        Err(Error::MissingContractExport)
    ));
    assert!(matches!(
        load("layout.json"),
        Err(Error::WrongContractLayout)
    ));
    assert!(matches!(
        load("unknown.json"),
        Err(Error::UnsupportedRequiredBits { .. })
    ));
    assert!(matches!(
        load("inconsistent.json"),
        Err(Error::InconsistentContract)
    ));
    writeln!(
        std::io::stdout(),
        "missing export, wrong layout, unknown capability, inconsistent rules refused before scan"
    )?;
    Ok(())
}

fn verify(
    rule: &Rule,
    scope: Scope,
    baseline: Baseline,
    schema: u32,
    id: &str,
    group: &str,
    inputs: &[&str],
) -> Result<(), Failure> {
    assert_eq!(rule.id, id);
    assert_eq!(rule.scope, scope);
    assert_eq!(rule.baseline, baseline);
    assert_eq!(rule.schema, schema);
    assert_eq!(rule.inputs, inputs);
    assert_eq!(rule.groups, [group]);
    writeln!(
        std::io::stdout(),
        "{} {} {} {} {}",
        rule.id,
        format!("{:?}", rule.scope).to_lowercase(),
        rule.schema,
        group,
        format!("{:?}", rule.baseline).to_lowercase()
    )?;
    Ok(())
}

fn verify_identity(eligible: &Rule, protected: &Rule) {
    use whippy_lint_host::identity::{Decision, Index, Subject};
    let owner = "lib/module/function";
    let first = eligible.baseline_key(owner, Subject::Source("f()"), 0);
    let repeated = eligible.baseline_key(owner, Subject::Source("f()"), 1);
    let virtual_site = protected.baseline_key(owner, Subject::Virtual("resource"), 0);
    let index = Index::new([first, virtual_site], [first, repeated, virtual_site]);
    assert_eq!(
        eligible.baseline_decision(&index, first),
        Decision::Suppress
    );
    assert_eq!(eligible.baseline_decision(&index, repeated), Decision::New);
    assert_eq!(
        protected.baseline_decision(&index, first),
        Decision::Protected
    );
    assert_eq!(
        protected.baseline_decision(&index, virtual_site),
        Decision::Protected
    );
}
