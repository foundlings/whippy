use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
use whippy_evidence::{Answer, Definition, Fact, Facts, Origin, Owner, Provenance, Reason, Want};

#[test]
fn lowers_the_reviewed_direct_fallback_shapes() {
    let source = SourceFile::parse(
        r#"
        fn make<T>() -> T { loop {} }
        struct FakeDefault;
        impl FakeDefault { fn default() -> Self { Self } }
        struct Foo;
        impl Foo { fn new() -> Self { Self } }
        fn cases(
            option: Option<Vec<u8>>,
            result: Result<Vec<u8>, ()>,
            map_or: Option<u8>,
            result_map_or: Result<u8, ()>,
            slot: &mut Option<u8>,
        ) {
            option.unwrap_or(make());
            option.unwrap_or(Vec::with_capacity(12));
            result.unwrap_or(make());
            result.unwrap_or(Vec::with_capacity(12));
            None::<FakeDefault>.unwrap_or(<FakeDefault>::default());
            None::<Foo>.unwrap_or(Foo::new());
            Some(String::from("a")).or(Some(String::from("b")));
            map_or.map_or(make(), |_| 0);
            map_or.map_or(make(), |value| value);
            map_or.map_or(make() + 2, |value| value);
            result_map_or.map_or(make(), |_| 0);
            result_map_or.map_or(make(), |value| value);
            slot.get_or_insert(make());
            map_or.and(make());
            result_map_or.and(make());
        }
        "#,
        Edition::Edition2024,
    );
    let sites = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::Site::lower(&call))
        .collect::<Vec<_>>();
    assert_eq!(sites.len(), 15);
    assert!(sites.iter().all(|site| {
        site.questions()
            .into_iter()
            .any(|ask| ask.want == Want::EagerFallback)
    }));
}

#[test]
fn lowers_ordinary_blocks_and_additions_but_not_deferred_fallbacks() {
    let source = SourceFile::parse(
        r#"
        fn make() -> i32 { 3 }
        fn cases(option: Option<i32>) {
            option.unwrap_or({ make() });
            option.unwrap_or(make() + 2);
            option.unwrap_or({ let value = make(); value + 2 });
            option.unwrap_or_else(|| make() + 2);
            option.map_or(make() + 2, |value| value);
            option.map_or_else(|| make() + 2, |value| value);
        }
        "#,
        Edition::Edition2024,
    );
    let calls = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::Site::lower(&call))
        .collect::<Vec<_>>();
    assert_eq!(calls.len(), 4);
}

#[test]
fn accepts_unsafe_tail_calls_and_preserves_the_unsafe_block_in_lazy_edits()
-> Result<(), &'static str> {
    let source = SourceFile::parse(
        r#"
        unsafe fn read(p: *const i32, offset: usize) -> i32 { *p.add(offset) }
        fn cases(option: Option<i32>, pointer: *const i32) {
            option.unwrap_or(unsafe { read(pointer, 1) });
            option.unwrap_or( unsafe { read(pointer,  2) }   );
            option.unwrap_or(unsafe { *pointer });
            option.unwrap_or(unsafe { 7 });
            option.unwrap_or(unsafe { let value = read(pointer, 3); value });
        }
        "#,
        Edition::Edition2024,
    );
    let calls = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .collect::<Vec<_>>();
    let direct = calls
        .iter()
        .filter_map(|call| super::Site::lower(call).map(|site| (call, site)))
        .collect::<Vec<_>>();
    let [(first, _), (second, _)] = direct.as_slice() else {
        return Err("expected exactly two unsafe fallbacks");
    };
    assert_eq!(
        super::nested_edit(first).as_deref(),
        Some("unwrap_or_else(|| unsafe { read(pointer, 1) })")
    );
    assert_eq!(
        super::nested_edit(second).as_deref(),
        Some("unwrap_or_else(|| unsafe { read(pointer,  2) })")
    );
    Ok(())
}

#[test]
fn lowers_literal_string_to_string_fallbacks_and_builds_lazy_edit() -> Result<(), &'static str> {
    let source = SourceFile::parse(
        r#"
        fn cases(option: Option<String>, other: Option<String>, name: &str) {
            option.unwrap_or("empty".to_string());
            other.unwrap_or(("").to_string());
            Some("present".to_string()).unwrap_or("empty".to_string()).len();
            option.unwrap_or(name.to_string());
            option.unwrap_or("empty".to_owned());
        }
        "#,
        Edition::Edition2024,
    );
    let calls = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .collect::<Vec<_>>();
    let direct = calls
        .iter()
        .filter_map(|call| super::Site::lower(call).map(|site| (call, site)))
        .collect::<Vec<_>>();
    assert_eq!(direct.len(), 3);
    assert_eq!(
        super::nested_edit(direct[0].0).as_deref(),
        Some("unwrap_or_else(|| \"empty\".to_string())")
    );
    assert_eq!(
        super::nested_edit(direct[1].0).as_deref(),
        Some("unwrap_or_else(|| (\"\").to_string())")
    );
    assert_eq!(
        super::nested_edit(direct[2].0).as_deref(),
        Some("unwrap_or_else(|| \"empty\".to_string())")
    );
    Ok(())
}

#[test]
fn ignores_non_fallback_methods_and_non_call_values() {
    let source = SourceFile::parse(
        r#"
        fn cases(option: Option<u8>, values: Vec<u8>) {
            option.unwrap_or(0);
            option.unwrap_or_else(|| 1);
            option.unwrap_or(values[0]);
            values.into_iter().next();
            option.unwrap_or_default();
        }
        "#,
        Edition::Edition2024,
    );
    let count = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::Site::lower(&call))
        .count();
    assert_eq!(count, 0);
}

#[test]
fn recognizes_standard_map_indexing_and_keeps_other_indices_out() -> Result<(), &'static str> {
    let source = SourceFile::parse(
        r#"
        use std::collections::{BTreeMap, HashMap};
        fn cases(option: Option<u8>, hash: HashMap<u8, u8>, tree: BTreeMap<u8, u8>, values: Vec<u8>) {
            option.unwrap_or(hash[&1]);
            option.unwrap_or(tree[&2]);
            option.unwrap_or(values[0]);
            option.unwrap_or([3, 4][0]);
            option.unwrap_or_else(|| hash[&2]);
        }
        "#,
        Edition::Edition2024,
    );
    let calls = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .collect::<Vec<_>>();
    let direct = calls
        .iter()
        .filter_map(|call| super::Site::lower(call))
        .collect::<Vec<_>>();
    assert_eq!(direct.len(), 2);
    assert!(direct.iter().all(|site| {
        let asks = site.questions();
        asks.get(1).is_some_and(|ask| ask.want == Want::Type)
    }));
    let first_call = calls.first().ok_or("direct call missing")?;
    assert_eq!(
        super::nested_edit(first_call).as_deref(),
        Some("unwrap_or_else(|| hash[&1])")
    );

    let site = direct.first().ok_or("map index site missing")?;
    let asks = site.questions();
    let map_facts: Facts = asks
        .into_iter()
        .map(|ask| Fact {
            ask,
            answer: match ask.want {
                Want::Definition => Answer::Definition(Definition::Method {
                    owner: Owner::Inherent {
                        origin: Origin::Builtin,
                        path: "option::Option".to_owned(),
                    },
                    name: "unwrap_or".to_owned(),
                }),
                Want::Type => Answer::Type(whippy_evidence::Type::Adt {
                    origin: Origin::Builtin,
                    path: "collections::hash::map::HashMap".to_owned(),
                    arguments: Vec::new(),
                }),
                Want::StandardDefaultFallback => Answer::Holds(false),
                _ => Answer::Unavailable(Reason::Unresolved),
            },
            provenance: Provenance::Source,
        })
        .collect();
    assert!(site.check(&map_facts).is_some());
    Ok(())
}

#[test]
fn requires_standard_method_and_eager_call_evidence() -> Result<(), &'static str> {
    let source = SourceFile::parse(
        "fn cases(option: Option<u8>) { option.unwrap_or(build()); }",
        Edition::Edition2024,
    );
    let site = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .find_map(|call| super::Site::lower(&call))
        .ok_or("missing direct fallback site")?;
    let facts = |eager: bool, default: Answer| {
        let mut default = Some(default);
        site.questions()
            .into_iter()
            .map(|ask| {
                let answer = match ask.want {
                    Want::Definition => Answer::Definition(Definition::Method {
                        owner: Owner::Inherent {
                            origin: Origin::Builtin,
                            path: "option::Option".to_owned(),
                        },
                        name: "unwrap_or".to_owned(),
                    }),
                    Want::EagerFallback => Answer::Holds(eager),
                    Want::StandardDefaultFallback => default
                        .take()
                        .unwrap_or(Answer::Unavailable(Reason::Unresolved)),
                    _ => Answer::Unavailable(Reason::Unresolved),
                };
                Fact {
                    ask,
                    answer,
                    provenance: Provenance::Source,
                }
            })
            .collect()
    };
    assert!(site.check(&facts(true, Answer::Holds(false))).is_some());
    assert!(site.check(&facts(false, Answer::Holds(false))).is_none());
    for evidence in [
        Answer::Holds(true),
        Answer::DefaultMethod(whippy_evidence::DefaultMethod::Unwrap),
        Answer::Unavailable(Reason::Unresolved),
    ] {
        assert!(site.check(&facts(true, evidence)).is_none());
    }
    Ok(())
}

#[test]
fn builds_lazy_map_or_edits_for_literal_string_length_casts() -> Result<(), &'static str> {
    let source = SourceFile::parse(
        r#"
        struct Custom;
        impl Custom { fn map_or(self, _: i32, _: impl FnOnce() -> i32) {} }
        fn cases(option: Option<i32>, result: Result<i32, ()>, custom: Custom, name: &str) {
            option.map_or("asd".to_string().len() as i32, |_| 0);
            result.map_or("asd".to_string().len() as i32, |_| 0);
            option.map_or("asd".to_string().len() as i64, |_| 0);
            option.map_or(name.to_string().len() as i32, |_| 0);
            option.map_or("asd".to_string().capacity() as i32, |_| 0);
            custom.map_or("asd".to_string().len() as i32, || 0);
        }
        "#,
        Edition::Edition2024,
    );
    let calls = source
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::MethodCallExpr::cast)
        .filter_map(|call| super::Site::lower(&call))
        .collect::<Vec<_>>();
    let [option_site, result_site, custom_site] = calls.as_slice() else {
        return Err("expected two standard and one custom cast site");
    };

    let edit_for = |site: &super::Site, path: &str| {
        let facts = site
            .questions()
            .into_iter()
            .map(|ask| Fact {
                ask,
                answer: match ask.want {
                    Want::Definition => Answer::Definition(Definition::Method {
                        owner: Owner::Inherent {
                            origin: Origin::Builtin,
                            path: path.to_owned(),
                        },
                        name: "map_or".to_owned(),
                    }),
                    Want::EagerFallback => Answer::Holds(true),
                    Want::StandardDefaultFallback => Answer::Holds(false),
                    _ => Answer::Unavailable(Reason::Unresolved),
                },
                provenance: Provenance::Source,
            })
            .collect();
        site.cast_edit(&facts)
    };
    assert_eq!(
        edit_for(option_site, "option::Option").as_deref(),
        Some("map_or_else(|| \"asd\".to_string().len() as i32, |_| 0)")
    );
    assert_eq!(
        edit_for(result_site, "result::Result").as_deref(),
        Some("map_or_else(|_| \"asd\".to_string().len() as i32, |_| 0)")
    );
    let missing: Facts = Vec::new();
    assert!(option_site.cast_edit(&missing).is_none());
    assert!(edit_for(custom_site, "custom::Custom").is_none());
    Ok(())
}
