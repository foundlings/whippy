use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Origin, PointerCheck, StandardVariant, Type, Want};

fn sites(source: &str) -> Vec<super::Site> {
    SourceFile::parse(source, Edition::Edition2024)
        .tree()
        .syntax()
        .descendants()
        .filter(|node| ast::IfExpr::can_cast(node.kind()))
        .filter_map(|node| super::lower(&node))
        .collect()
}

#[test]
fn lowers_tuple_and_arithmetic_if_let_cases() {
    let found = sites(
        r#"
        fn pair(value: Option<&str>) -> (bool, &str) {
            if let Some(inner) = value { (true, inner) } else { (false, "fallback") }
        }
        fn square(value: Option<u32>) -> u32 {
            if let Some(x) = value {
                let y = x * x;
                y * y
            } else {
                13
            }
        }
        "#,
    );
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|site| !site.range.is_empty()));
}

#[test]
fn requires_standard_some_evidence() {
    let found = sites(
        "fn pair(value: Option<u8>) -> u8 { if let Some(inner) = value { inner } else { 0 } }",
    );
    assert!(
        found
            .iter()
            .flat_map(|site| site.questions())
            .any(|ask| { ask.want == Want::StandardVariant(StandardVariant::OptionSome) })
    );
    let option = Type::Adt {
        origin: Origin::Builtin,
        path: "option::Option".to_owned(),
        arguments: vec![Type::Integer("u8".to_owned())],
    };
    assert_eq!(found.len(), 1);
    assert!(found.first().is_some_and(|site| {
        site.check(&test_facts(site, true, option.clone()))
            .is_some()
    }));
    assert!(
        found
            .first()
            .is_some_and(|site| { site.check(&test_facts(site, false, option)).is_none() })
    );
}

#[test]
fn suggests_exact_map_or_replacements_as_maybe_incorrect() {
    let found = sites(
        r#"
        fn pair(value: Option<&str>) -> (bool, &str) {
            if let Some(inner) = value { (true, inner) } else { (false, "fallback") }
        }
        fn square(value: Option<u32>) -> u32 {
            if let Some(x) = value {
                //~^ option_if_let_else
                let y = x * x;
                y * y
            } else {
                13
            }
        }
        "#,
    );
    let option = Type::Adt {
        origin: Origin::Builtin,
        path: "option::Option".to_owned(),
        arguments: vec![Type::Integer("u32".to_owned())],
    };
    let edits = found
        .iter()
        .filter_map(|site| {
            site.check(&test_facts(site, true, option.clone()))
                .map(|(_, edit)| edit.replacement.as_str())
        })
        .collect::<Vec<_>>();
    assert_eq!(
        edits,
        [
            "value.map_or((false, \"fallback\"), |inner| (true, inner))",
            "value.map_or(13, |x| {\n                //~^ option_if_let_else\n                let y = x * x;\n                y * y\n            })",
        ]
    );
}

#[test]
fn rejects_else_if_const_complex_patterns_and_control_flow() {
    let found = sites(
        r#"
        fn chained(value: Option<u8>) -> u8 {
            if let Some(x) = value { x } else if let Some(y) = value { y } else { 0 }
        }
        const fn constant(value: Option<u8>) -> u8 {
            if let Some(x) = value { x } else { 0 }
        }
        fn complex(value: Option<(u8, u8)>) -> u8 {
            if let Some((0, y)) = value { y } else { 1 }
        }
        fn exits(value: Option<u8>) -> u8 {
            if let Some(x) = value { return x; } else { 0 }
        }
        "#,
    );
    assert!(found.is_empty());
}

fn test_facts(site: &super::Site, standard: bool, ty: Type) -> whippy_evidence::Facts {
    use whippy_evidence::{Answer, Fact, Provenance};
    let facts = crate::option_transform::test_facts(&site.proof, true, ty);
    facts
        .into_vec()
        .into_iter()
        .map(|fact| {
            if matches!(fact.ask.want, Want::StandardVariant(_)) {
                Fact {
                    ask: fact.ask,
                    provenance: Provenance::Source,
                    answer: Answer::Holds(standard),
                }
            } else {
                fact
            }
        })
        .collect()
}

#[test]
fn lowers_simple_option_match_cases() {
    let found = SourceFile::parse(
        "fn text(value: Option<String>) -> usize { match value { Some(s) => s.len(), None => 3 } }\nfn add(value: Option<u32>) -> u32 { match Some(2u32) { Some(x) => x + 1, None => 4 } }\nfn borrowed(value: Option<&str>) -> usize { match value { Some(s) => s.len(), None => 0 } }",
        Edition::Edition2024,
    )
    .tree()
    .syntax()
    .descendants()
    .filter(|node| ast::MatchExpr::can_cast(node.kind()))
    .filter_map(|node| super::lower(&node))
    .collect::<Vec<_>>();
    assert_eq!(found.len(), 3);
    assert!(found.iter().all(|site| !site.range.is_empty()));
}

#[test]
fn lowers_borrowed_option_matches_with_direct_function_calls() {
    let parsed = SourceFile::parse(
        "fn shared(initial: &Option<String>) -> u32 { match initial { Some(value) => do_something(value), None => 42 } }\nfn mutable(initial: &mut Option<String>) -> u32 { match initial { Some(value) => do_something_mut(value), None => 42 } }\nfn do_something(_value: &String) -> u32 { 1 }\nfn do_something_mut(_value: &mut String) -> u32 { 1 }",
        Edition::Edition2024,
    );
    let found = parsed
        .tree()
        .syntax()
        .descendants()
        .filter(|node| ast::MatchExpr::can_cast(node.kind()))
        .filter_map(|node| super::lower(&node))
        .collect::<Vec<_>>();

    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|site| {
        site.questions()
            .any(|ask| ask.want == Want::PointerCheck(PointerCheck::MutableReferenceOperand))
    }));

    let edits = found
        .iter()
        .enumerate()
        .filter_map(|(index, site)| {
            site.check(&borrowed_option_facts(site, index == 1, true))
                .map(|(_, edit)| edit.replacement.as_str())
        })
        .collect::<Vec<_>>();
    assert_eq!(
        edits,
        [
            "initial.as_ref().map_or(42, |value| do_something(value))",
            "initial.as_mut().map_or(42, |value| do_something_mut(value))",
        ]
    );
}

#[test]
fn borrowed_option_matches_require_available_pointer_and_exact_single_reference_type() {
    let parsed = SourceFile::parse(
        "fn shared(initial: &Option<String>) -> u32 { match initial { Some(value) => do_something(value), None => 42 } }\nfn nested(initial: &&Option<String>) -> u32 { match initial { Some(value) => do_something(value), None => 42 } }\nfn do_something(_value: &String) -> u32 { 1 }",
        Edition::Edition2024,
    );
    let found = parsed
        .tree()
        .syntax()
        .descendants()
        .filter(|node| ast::MatchExpr::can_cast(node.kind()))
        .filter_map(|node| super::lower(&node))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 2);
    let Some(site) = found.first() else {
        return;
    };
    assert!(
        site.check(&borrowed_option_facts(site, true, true))
            .is_some()
    );
    assert!(
        site.check(&borrowed_option_facts(site, false, true))
            .is_some()
    );
    assert!(
        site.check(&borrowed_option_facts(site, true, false))
            .is_none()
    );
    assert!(
        site.check(&borrowed_option_facts_with(site, None, true, 1, false))
            .is_none()
    );
    assert!(site.check(&whippy_evidence::Facts::default()).is_none());
    let Some(nested) = found.get(1) else {
        return;
    };
    assert!(
        nested
            .check(&borrowed_option_facts_with(
                nested,
                Some(false),
                true,
                2,
                false
            ))
            .is_none()
    );
    assert!(
        site.check(&borrowed_option_facts_with(
            site,
            Some(false),
            true,
            1,
            true
        ))
        .is_none()
    );
}

#[test]
fn borrowed_option_match_calls_require_one_bare_argument_and_a_direct_path() {
    let found = SourceFile::parse(
        "fn multiple(initial: &Option<String>) -> u32 { match initial { Some(value) => use_value(value, 1), None => 42 } }\nfn qualified(initial: &Option<String>) -> u32 { match initial { Some(value) => helpers::use_value(value), None => 42 } }\nfn use_value(_value: &String, _other: u32) -> u32 { 1 }\nmod helpers { pub fn use_value(_value: &String) -> u32 { 1 } }",
        Edition::Edition2024,
    )
    .tree()
    .syntax()
    .descendants()
    .filter(|node| ast::MatchExpr::can_cast(node.kind()))
    .filter_map(|node| super::lower(&node))
    .collect::<Vec<_>>();
    assert!(found.is_empty());
}

fn borrowed_option_facts(
    site: &super::Site,
    mutable: bool,
    standard: bool,
) -> whippy_evidence::Facts {
    borrowed_option_facts_with(site, Some(mutable), standard, 1, false)
}

fn borrowed_option_facts_with(
    site: &super::Site,
    mutable: Option<bool>,
    standard: bool,
    reference_depth: usize,
    custom_option: bool,
) -> whippy_evidence::Facts {
    use whippy_evidence::{Answer, Fact, Provenance};
    let mut option = Type::Adt {
        origin: if custom_option {
            Origin::Local
        } else {
            Origin::Builtin
        },
        path: if custom_option {
            "custom::Option"
        } else {
            "option::Option"
        }
        .to_owned(),
        arguments: vec![Type::Adt {
            origin: Origin::Builtin,
            path: "string::String".to_owned(),
            arguments: Vec::new(),
        }],
    };
    for _ in 0..reference_depth {
        option = Type::Reference(Box::new(option));
    }
    site.questions()
        .map(|ask| Fact {
            ask,
            answer: match ask.want {
                Want::StandardVariant(_)
                | Want::SameType(_)
                | Want::PointerCheck(PointerCheck::FunctionItemOperand) => Answer::Holds(standard),
                Want::PointerCheck(PointerCheck::MutableReferenceOperand) => mutable.map_or(
                    Answer::Unavailable(whippy_evidence::Reason::UnknownType),
                    Answer::Holds,
                ),
                Want::Type => Answer::Type(option.clone()),
                _ => Answer::Unavailable(whippy_evidence::Reason::UnknownType),
            },
            provenance: Provenance::Source,
        })
        .collect()
}

#[test]
fn rejects_guarded_and_result_matches() {
    let found = SourceFile::parse(
        "fn guarded(value: Option<u8>) -> u8 { match value { Some(x) if x > 0 => x, _ => 0 } }\nfn result(value: Result<u8, u8>) -> u8 { match value { Ok(x) => x, Err(_) => 0 } }",
        Edition::Edition2024,
    )
    .tree()
    .syntax()
    .descendants()
    .filter(|node| ast::MatchExpr::can_cast(node.kind()))
    .filter_map(|node| super::lower(&node))
    .collect::<Vec<_>>();
    assert!(found.is_empty());
}

#[test]
fn passes_local_zero_arg_fallback_closure_lazily() {
    let found = sites(
        r#"
        fn choose(input: Option<i32>) -> i32 {
            let backup = || { println!("fallback"); 8 };
            if let Some(number) = input { number } else { backup() }
        }
        "#,
    );
    assert_eq!(found.len(), 1);
    let option = Type::Adt {
        origin: Origin::Builtin,
        path: "option::Option".to_owned(),
        arguments: vec![Type::Integer("i32".to_owned())],
    };
    let replacement = found.first().and_then(|site| {
        site.check(&test_facts(site, true, option))
            .map(|(_, edit)| edit.replacement.as_str())
    });
    assert_eq!(
        replacement,
        Some("input.map_or_else(backup, |number| number)")
    );
}

#[test]
fn requires_a_prior_local_zero_arg_closure_for_lazy_fallback() {
    let found = sites(
        r#"
        fn choose(input: Option<i32>) -> i32 {
            if let Some(number) = input { number } else { backup() }
        }
        fn with_argument(input: Option<i32>) -> i32 {
            let backup = |value| value;
            if let Some(number) = input { number } else { backup(8) }
        }
        "#,
    );
    assert!(found.is_empty());
}

#[test]
fn lowers_closed_arithmetic_fallback_blocks_lazily() {
    let found = sites(
        r#"
        fn choose(input: Option<i32>) -> i32 {
            if let Some(number) = input { number * number } else {
                let mut backup = 2;
                backup = (backup + 8 / backup) / 2;
                backup = backup + 1;
                backup
            }
        }
        "#,
    );
    assert_eq!(found.len(), 1);
    let option = Type::Adt {
        origin: Origin::Builtin,
        path: "option::Option".to_owned(),
        arguments: vec![Type::Integer("i32".to_owned())],
    };
    let replacement = found.first().and_then(|site| {
        site.check(&test_facts(site, true, option))
            .map(|(_, edit)| edit.replacement.as_str())
    });
    assert_eq!(
        replacement,
        Some(
            "input.map_or_else(|| {\n                let mut backup = 2;\n                backup = (backup + 8 / backup) / 2;\n                backup = backup + 1;\n                backup\n            }, |number| number * number)"
        )
    );
}

#[test]
fn rejects_open_or_unbounded_arithmetic_fallback_blocks() {
    let found = sites(
        r#"
        fn captured(input: Option<i32>, total: &mut i32) -> i32 {
            if let Some(number) = input { number * number } else {
                let mut backup = 2;
                *total = backup;
                backup
            }
        }
        fn exits(input: Option<i32>) -> i32 {
            if let Some(number) = input { number * number } else {
                let mut backup = 2;
                return backup;
            }
        }
        fn extra_binding(input: Option<i32>) -> i32 {
            if let Some(number) = input { number * number } else {
                let mut backup = 2;
                let other = backup + 1;
                other
            }
        }
        "#,
    );
    assert!(found.is_empty());
}

#[test]
fn lowers_owned_byte_slice_result_fallback() {
    let found = sites(
        "fn copy(r: Result<&[u8], ()>) -> Vec<u8> { if let Ok(s) = r { s.to_owned() } else { Vec::new() } }",
    );
    assert_eq!(found.len(), 1);
    assert!(found.first().is_some_and(|site| {
        site.questions()
            .any(|ask| ask.want == Want::StandardVariant(StandardVariant::ResultOk))
            && site
                .questions()
                .any(|ask| ask.want == Want::StandardItem(whippy_evidence::StandardItem::ToOwned))
            && site
                .questions()
                .any(|ask| ask.want == Want::StandardItem(whippy_evidence::StandardItem::VecNew))
            && site.check(&result_facts(site)).is_some_and(|(_, edit)| {
                edit.replacement == "r.map_or_else(|_| Vec::new(), |s| s.to_owned())"
            })
    }));
}

fn result_facts(site: &super::Site) -> whippy_evidence::Facts {
    use whippy_evidence::{Answer, Fact, Provenance};
    site.questions()
        .map(|ask| {
            let answer = if ask.want != Want::Type {
                Answer::Holds(true)
            } else if site.questions().any(|other| {
                other.span == ask.span
                    && other.want == Want::StandardItem(whippy_evidence::StandardItem::ToOwned)
            }) {
                Answer::Type(Type::Adt {
                    origin: Origin::Builtin,
                    path: "vec::Vec".to_owned(),
                    arguments: vec![Type::Integer("u8".to_owned())],
                })
            } else {
                Answer::Type(Type::Adt {
                    origin: Origin::Builtin,
                    path: "result::Result".to_owned(),
                    arguments: vec![Type::Other, Type::Other],
                })
            };
            Fact {
                ask,
                answer,
                provenance: Provenance::Source,
            }
        })
        .collect()
}

#[test]
fn cloned_string_match_preserves_the_binding_and_requires_an_explicit_error() {
    let parsed = SourceFile::parse(
        r#"
        fn f(r: Result<String, ()>) -> String {
            match r { Err(_) => String::new(), Ok(word) => word.clone() }
        }
        fn g(r: Result<String, ()>) -> String {
            match r { Ok(s) => s.clone(), _ => String::new() }
        }
        fn h(r: Result<String, ()>) -> String {
            match r { Ok(s) => s.clone(), /* keep */ Err(_) => String::new() }
        }
        fn i(r: Result<String, ()>, other: String) -> String {
            match r { Ok(s) => other.clone(), Err(_) => String::new() }
        }
    "#,
        Edition::Edition2024,
    );
    let found = parsed
        .tree()
        .syntax()
        .descendants()
        .filter_map(|n| super::lower(&n))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1);
    assert!(found.first().is_some_and(|site| {
        site.questions()
            .any(|ask| ask.want == Want::StringFact(whippy_evidence::StringFact::OwnedString))
            && site.check(&result_facts(site)).is_some_and(|(_, edit)| {
                edit.replacement == "r.map_or_else(|_| String::new(), |word| word.clone())"
            })
    }));
}

#[test]
fn only_leading_standalone_line_comments_allow_a_string_review_edit() {
    for (before, between, expected) in [
        ("\n// rationale\n", "", 1),
        (" // trailing\n", "", 0),
        ("\n/* block */\n", "", 0),
        ("", "\n// next arm\n", 0),
    ] {
        let source = format!(
            "fn f(r: Result<String, ()>) -> String {{ match r {{{before}Ok(s) => s.clone(),{between}Err(_) => String::new() }} }}"
        );
        let parsed = SourceFile::parse(&source, Edition::Edition2024);
        let count = parsed
            .tree()
            .syntax()
            .descendants()
            .filter_map(|n| super::lower(&n))
            .count();
        assert_eq!(count, expected, "{source}");
    }
}
