use super::Reach;
use std::collections::BTreeSet;

#[test]
fn chains_renames_and_built_names_reach_but_calm_macros_do_not() {
    let names = BTreeSet::from(["panic".to_owned()]);
    let reach = Reach::build(
        &names,
        &BTreeSet::new(),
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
        &names,
        &BTreeSet::new(),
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
