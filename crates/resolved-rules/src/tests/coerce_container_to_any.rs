use ra_ap_syntax::AstNode;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{AnyBorrow, Answer, Fact, Facts, Provenance};

fn sites(source: &str) -> Vec<(String, super::Site)> {
    let parsed = SourceFile::parse(source, Edition::CURRENT);
    parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|node| super::Site::lower(&node).map(|site| (node.text().to_string(), site)))
        .collect()
}

fn checked(source: &str, expected: &[(&str, AnyBorrow, &str)]) -> Result<(), &'static str> {
    let lowered = sites(source);
    if lowered.len() != expected.len() {
        return Err("unexpected lowered site count");
    }
    for ((_, site), (message, kind, replacement)) in lowered.iter().zip(expected) {
        let fact = Fact {
            ask: site.ask(),
            provenance: Provenance::Source,
            answer: Answer::AnyBorrow(Some(*kind)),
        };
        let (candidate, actual_replacement) = site
            .check(&std::iter::once(fact).collect())
            .ok_or("missing resolved candidate")?;
        if candidate.message != *message || actual_replacement != *replacement {
            return Err("candidate message or replacement differed");
        }
    }
    Ok(())
}

#[test]
fn suggests_direct_and_local_dereferences() -> Result<(), &'static str> {
    checked(
        "fn f(value: Box<dyn std::any::Any>, borrowed: &Box<dyn std::any::Any>) { take(&value); take(borrowed); let _: &dyn std::any::Any = &value; } fn take(_: &dyn std::any::Any) {}",
        &[
            (
                "coercing `&std::boxed::Box<dyn std::any::Any>` to `&dyn Any`",
                AnyBorrow::Shared,
                "&*value",
            ),
            (
                "coercing `&std::boxed::Box<dyn std::any::Any>` to `&dyn Any`",
                AnyBorrow::Shared,
                "&**borrowed",
            ),
            (
                "coercing `&std::boxed::Box<dyn std::any::Any>` to `&dyn Any`",
                AnyBorrow::Shared,
                "&*value",
            ),
        ],
    )
}

#[test]
fn preserves_mutability_and_rejects_missing_evidence() -> Result<(), &'static str> {
    let lowered = sites(
        "fn f(mut value: Box<dyn std::any::Any>) { take(&mut value); let _: &mut dyn std::any::Any = &mut value; } fn take(_: &dyn std::any::Any) {}",
    );
    let first = lowered.first().ok_or("missing mutable-to-shared site")?;
    let fact = Fact {
        ask: first.1.ask(),
        provenance: Provenance::Source,
        answer: Answer::AnyBorrow(Some(AnyBorrow::MutableToShared)),
    };
    let (candidate, replacement) = first
        .1
        .check(&std::iter::once(fact).collect())
        .ok_or("missing mutable-to-shared candidate")?;
    if candidate.message != "coercing `&mut std::boxed::Box<dyn std::any::Any>` to `&dyn Any`"
        || replacement != "&*value"
    {
        return Err("mutable-to-shared replacement differed");
    }
    let second = lowered.get(1).ok_or("missing mutable target site")?;
    if second.1.check(&Facts::default()).is_some() {
        return Err("site matched without resolved evidence");
    }
    let fact = Fact {
        ask: second.1.ask(),
        provenance: Provenance::Source,
        answer: Answer::AnyBorrow(Some(AnyBorrow::Mutable)),
    };
    let (candidate, replacement) = second
        .1
        .check(&std::iter::once(fact).collect())
        .ok_or("missing mutable target candidate")?;
    if candidate.message != "coercing `&mut std::boxed::Box<dyn std::any::Any>` to `&mut dyn Any`"
        || replacement != "&mut *value"
    {
        return Err("mutable target replacement differed");
    }
    Ok(())
}
