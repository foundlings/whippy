#![allow(dead_code)]
#[cfg(typo)]
fn one() {}
#[cfg_attr(unknown, allow(dead_code))]
fn two() {}
#[cfg(any(all(bug, unix), other))]
fn three() {}
#[cfg(feature = "enabled")]
fn four() {}
#[cfg(flavor = "abc")]
fn five() {}
#[cfg(configured)]
fn declared() {}
#[cfg(not(undocumented))]
fn six() {}
#[allow(unexpected_cfgs)]
#[cfg(seven)]
fn seven() {}
#[allow(unexpected_cfgs)]
mod quiet {
    #[cfg(nine)]
    fn nine() {}
}
#[cfg(any())]
mod out {
    #[cfg(nope)]
    fn nope() {}
}
#[cfg(any())]
#[cfg(never)]
fn inactive() {}
#[cfg_attr(any(), cfg(disabled))]
fn disabled() {}
#[deny(unexpected_cfgs)]
mod louder {
    #[cfg(loud)]
    fn loud() {}
}
fn main() {}
#[allow(unexpected_cfgs)]
#[cfg(not(local_allow))]
fn still_reported() {}
#[cfg_attr(not(toggle), cfg(inner_flag))]
fn nested() {}
#[cfg(any(test, doc, doctest, unix, windows, debug_assertions, proc_macro, clippy, rust_analyzer))]
fn known() {}
#[cfg(all(declared_too, configured))]
fn inherited() {}
#[cfg(another_flag)]
#[cfg_attr(ignored_attr, cold)]
fn last() {}
