use ra_ap_syntax::{AstNode, Edition, SourceFile};
use whippy_evidence::{Answer, Definition, Fact, Facts, Origin, Owner, Provenance, Type};

fn reports_method(method: &str, standard: bool, output: Type) -> Option<bool> {
    let source = format!("fn f(value: std::num::NonZeroU32) {{ let _ = value.get().{method}(); }}");
    let tree = SourceFile::parse(&source, Edition::Edition2024).tree();
    let site = tree
        .syntax()
        .descendants()
        .find_map(|node| super::Site::lower(&node))?;
    let [get, before, after] = site.asks();
    let definition = if standard {
        Definition::Method {
            owner: Owner::Inherent {
                origin: Origin::Builtin,
                path: "num::NonZero".to_owned(),
            },
            name: "get".to_owned(),
        }
    } else {
        Definition::Method {
            owner: Owner::Inherent {
                origin: Origin::Local,
                path: "crate::Custom".to_owned(),
            },
            name: "get".to_owned(),
        }
    };
    let facts: Facts = [
        Fact {
            ask: get,
            answer: Answer::Definition(definition),
            provenance: Provenance::Source,
        },
        Fact {
            ask: before,
            answer: Answer::Type(Type::Integer("u32".to_owned())),
            provenance: Provenance::Source,
        },
        Fact {
            ask: after,
            answer: Answer::Type(output),
            provenance: Provenance::Source,
        },
    ]
    .into_iter()
    .collect();
    Some(site.check(&facts).is_some())
}

fn reports(standard: bool, output: Type) -> Option<bool> {
    reports_method("leading_zeros", standard, output)
}

#[test]
fn requires_standard_nonzero_and_the_same_integer_result_type() {
    assert_eq!(reports(true, Type::Integer("u32".to_owned())), Some(true));
    assert_eq!(reports(true, Type::Integer("u64".to_owned())), Some(false));
    assert_eq!(reports(false, Type::Integer("u32".to_owned())), Some(false));
    assert_eq!(
        reports_method("is_power_of_two", true, Type::Other),
        Some(true)
    );
    assert_eq!(
        reports_method("ilog2", true, Type::Integer("u32".to_owned())),
        Some(true)
    );
}
