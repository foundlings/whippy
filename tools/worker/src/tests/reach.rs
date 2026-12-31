use super::Reach;
use std::collections::BTreeSet;

#[test]
fn chains_renames_and_built_names_reach_but_calm_macros_do_not() {
    let names = BTreeSet::from(["panic".to_owned()]);
    let reach = Reach::build(
        &whippy_evidence::Targets {
            names,
            ..Default::default()
        },
        [
            "macro_rules! end { () => { panic!() } }
             macro_rules! calm_end { () => { 1 } }",
            "use dep::end as finish;
             macro_rules! middle { () => { $crate::finish!() } }
             macro_rules! start { () => { middle!() } }
             macro_rules! calm { () => { $crate::calm_end!() } }
             macro_rules! callback { ($m:ident) => { $m!() } }
             macro_rules! format { ($($t:tt)*) => { 0 } }",
        ]
        .into_iter(),
    );
    for name in ["end", "middle", "start", "callback", "never_defined"] {
        assert!(reach.matters(name, "()", false), "{name}");
    }
    for name in ["calm", "calm_end", "format"] {
        assert!(!reach.matters(name, "()", false), "{name}");
    }
    assert!(reach.matters("format", "(\"{}\", middle!())", false));
    assert!(!reach.matters("format", "(\"{}\", calm!())", false));
    assert!(!reach.matters("format", "(x.unwrap())", false));
    assert!(reach.matters("format", "(x.unwrap())", true));
}

#[test]
fn only_an_import_renames_a_macro() {
    let names = BTreeSet::from(["panic".to_owned()]);
    let reach = Reach::build(
        &whippy_evidence::Targets {
            names,
            ..Default::default()
        },
        [
            "// the same as quiet here: panic as ever
             macro_rules! quiet { () => { 1 } }
             fn f() { let x = panic as fn(); let s = \"panic as quiet\"; }",
            "use dep::{other, panic as loud};",
        ]
        .into_iter(),
    );
    assert!(!reach.matters("quiet", "()", false));
    assert!(reach.why("loud").len() > 1);
}

#[test]
fn template_cast_reach_requires_visible_cast_tokens() {
    let reach = Reach::build(
        &whippy_evidence::Targets {
            template_casts: true,
            ..Default::default()
        },
        ["macro_rules! narrow { () => { 1_f64 as f32 } }
             macro_rules! caller { () => { narrow!() } }
             macro_rules! string { () => { \"as\" } }
             macro_rules! calm { () => { 1 } }"]
        .into_iter(),
    );
    assert!(reach.reaches_template("narrow", "()"));
    assert!(reach.reaches_template("caller", "()"));
    assert!(reach.reaches_template("calm", "(narrow!())"));
    assert!(!reach.reaches_template("unknown", "()"));
    assert!(!reach.reaches_template("string", "()"));
    assert!(!reach.reaches_template("calm", "(1_f64 as f32)"));
}

#[test]
fn field_reach_preserves_call_edges_and_prunes_unrelated_templates() {
    let reach = Reach::build(
        &whippy_evidence::Targets {
            template_fields: true,
            ..Default::default()
        },
        ["macro_rules! record { () => { S { r#key: key } } }
          macro_rules! caller { () => { record!() } }
          macro_rules! cast { () => { 1f64 as f32 } }
          macro_rules! quiet { ($x:expr) => { S { key: $x } } }"]
        .into_iter(),
    );
    assert!(reach.reaches_template("record", "()"));
    assert!(reach.reaches_template("caller", "()"));
    assert!(reach.reaches_template("quiet", "(record!())"));
    assert!(!reach.reaches_template("cast", "()"));
    assert!(!reach.reaches_template("quiet", "(key)"));
}

#[test]
fn arithmetic_template_reach_preserves_nested_call_edges() {
    let reach = Reach::build(
        &whippy_evidence::Targets {
            template_arithmetic: true,
            ..Default::default()
        },
        ["macro_rules! add { ($x:expr) => { $x + 1_u32 } }
          macro_rules! forward { ($x:expr) => { add!($x) } }
          macro_rules! quiet { ($x:expr) => { $x } }"]
            .into_iter(),
    );
    assert!(reach.reaches_template("forward", "(value)"));
    assert!(!reach.reaches_template("quiet", "(value)"));
}
