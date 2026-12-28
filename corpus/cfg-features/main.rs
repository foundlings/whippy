#![allow(dead_code)]
#[cfg(feature = "defined")]
fn inactive() {}
#[cfg(feature = "new")]
fn added() {}
#[cfg(feature)]
fn bare() {}
#[cfg(any(feature = "new", feature = "missing"))]
fn either() {}
#[cfg_attr(not(feature = r#"new"#), allow(dead_code))]
fn attr() {}
#[cfg(any())]
#[cfg(feature = "skipped")]
fn gated() {}
#[cfg_attr(any(), cfg(feature = "skipped"))]
fn nested() {}
#[allow(unexpected_cfgs)]
mod quiet {
    #[cfg(feature = "quiet")]
    fn local() {}
}
#[deny(unexpected_cfgs)]
mod loud {
    #[cfg(all(feature = "defined", feature = "loud"))]
    fn local() {}
}
#[cfg_attr(not(feature = "defined"), cfg(feature = "nested"))]
fn inner() {}
#[cfg(feature = "defin\x65d")]
fn escaped() {}
fn main() {}
