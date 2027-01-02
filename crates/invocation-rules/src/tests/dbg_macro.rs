use super::check;
use crate::{Target, example};
use whippy_clippy_config::settings::Settings;
use whippy_evidence::Origin;

#[test]
fn reports_standard_calls_and_honors_test_configuration() {
    let invocation = example(false);
    let settings = Settings::default();
    assert!(
        check(
            &invocation,
            Origin::Builtin,
            "std::dbg",
            &settings,
            Target::Normal
        )
        .is_some()
    );
    assert!(
        check(
            &invocation,
            Origin::Builtin,
            "std::macros::dbg",
            &settings,
            Target::Normal
        )
        .is_some()
    );
    assert!(
        check(
            &invocation,
            Origin::Local,
            "std::dbg",
            &settings,
            Target::Normal
        )
        .is_none()
    );
    assert!(
        check(
            &invocation,
            Origin::Builtin,
            "std::format",
            &settings,
            Target::Normal
        )
        .is_none()
    );
    assert!(
        check(
            &invocation,
            Origin::Builtin,
            "std::dbg",
            &settings,
            Target::Test
        )
        .is_some()
    );

    let mut settings = settings;
    settings.allow_dbg_in_tests = true;
    assert!(
        check(
            &invocation,
            Origin::Builtin,
            "std::dbg",
            &settings,
            Target::Test
        )
        .is_none()
    );
    assert!(
        check(
            &invocation,
            Origin::Builtin,
            "std::dbg",
            &settings,
            Target::Normal
        )
        .is_some()
    );
}

#[test]
fn written_print_arguments_preserve_ranges_and_require_evidence() {
    use ra_ap_syntax::{AstNode, Edition, SourceFile};
    use whippy_evidence::{Answer, Fact, Facts, Provenance};

    let input = r#"fn f() {
        println!("{} {} {}", dbg!(a), std::dbg!(b), dbg!(a + b));
        print!("{}", other::dbg!(a));
        custom!("{}", dbg!(a));
    }"#;
    let file = SourceFile::parse(input, Edition::CURRENT).tree();
    let mut sites = Vec::new();
    for node in file.syntax().descendants() {
        crate::Invocation::lower_with_arguments(
            &node,
            Edition::CURRENT,
            &crate::FormatWrappers::default(),
            |_, _| {},
            |expr, map| sites.extend(super::Printed::lower(&expr, map)),
        );
    }
    let written: Vec<_> = sites
        .iter()
        .map(|site| {
            (
                input.get(std::ops::Range::<usize>::from(site.range)),
                site.replacement.as_str(),
            )
        })
        .collect();
    assert_eq!(
        written,
        [(Some("dbg!(a)"), "a"), (Some("std::dbg!(b)"), "b")]
    );
    for site in sites {
        for holds in [false, true] {
            let facts = Facts::from_iter([Fact {
                ask: site.ask(),
                answer: Answer::Holds(holds),
                provenance: Provenance::Source,
            }]);
            assert_eq!(site.check(&facts).is_some(), holds);
        }
    }
}

#[test]
fn forwarded_empty_arguments_resolve_only_one_or_two_wrappers() {
    use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};

    let input = r#"macro_rules! forward { ($value:expr) => { $value; }; }
macro_rules! pass { ($value:expr) => { $value; }; }
macro_rules! ignore { ($value:expr) => { () }; }
fn f() {
    forward!(dbg!());
    pass!(forward!(std::dbg!()));
    ignore!(dbg!());
    forward!(dbg!(value));
}"#;
    let file = SourceFile::parse(input, Edition::CURRENT).tree();
    let mut sites = Vec::new();
    for call in file.syntax().descendants().filter_map(ast::MacroCall::cast) {
        sites.extend(super::Printed::forwarded(call.syntax()));
    }
    let written: Vec<_> = sites
        .iter()
        .map(|site| input.get(std::ops::Range::<usize>::from(site.range)))
        .collect();
    assert_eq!(
        written,
        [Some("dbg!()"), Some("std::dbg!()"), Some("dbg!()")]
    );
    assert!(sites.iter().all(|site| site.replacement == "()"));
}
