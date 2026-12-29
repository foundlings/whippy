use super::*;
use ra_ap_syntax::{Edition, SourceFile};
use whippy_evidence::{Fact, Provenance, Reason};

fn reports(expression: &str, receiver: &Type, divisor: Constant) -> bool {
    let source = format!("fn f() {{ let _ = {expression}; }}");
    let parsed = SourceFile::parse(&source, Edition::Edition2024);
    let Some(site) = parsed
        .tree()
        .syntax()
        .descendants()
        .find_map(|node| Site::lower(&node))
    else {
        return false;
    };
    let facts = site
        .asks()
        .into_iter()
        .map(|ask| Fact {
            answer: if matches!(&ask.want, Want::Receiver) {
                Answer::Type(receiver.clone())
            } else if matches!(&ask.want, Want::DirectConstant) {
                Answer::Constant(divisor)
            } else {
                Answer::Unavailable(Reason::UnknownType)
            },
            ask,
            provenance: Provenance::Source,
        })
        .collect::<Facts>();
    site.check(&facts).is_some()
}

#[test]
fn limits_the_check_to_standard_duration_subsecond_divisors() {
    let duration = Type::Adt {
        origin: Origin::Builtin,
        path: "time::Duration".to_owned(),
        arguments: Vec::new(),
    };
    assert!(reports(
        "duration.subsec_nanos() / 1_000",
        &duration,
        Constant::Integer(1_000),
    ));
    assert!(reports(
        "duration.subsec_nanos() / 1_000_000",
        &duration,
        Constant::Integer(1_000_000),
    ));
    assert!(!reports(
        "duration.subsec_nanos() / 999",
        &duration,
        Constant::Integer(999),
    ));
    assert!(!reports(
        "duration.subsec_nanos() / 1_000",
        &Type::Adt {
            origin: Origin::Local,
            path: "time::Duration".to_owned(),
            arguments: Vec::new(),
        },
        Constant::Integer(1_000),
    ));
    assert!(!reports(
        "duration.subsec_nanos() / divisor",
        &duration,
        Constant::Runtime,
    ));
}
