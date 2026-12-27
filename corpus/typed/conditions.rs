#![allow(unused_parens)]
fn check(a: bool, b: bool) {
    if a { if b {} }
    if a { ((if b {})) }
    if a { if b {} /* keep */ }
    if a { /* keep */ if b {} }
    if a { (/* keep */ if b {}) }
    if a { if b {}; }
    if a { { if b {} } }
    if a { if b {} else {} }
    if a { if b {} } else {}
    if a { #[allow(unused)] if b {} }
    if a { (if b {}); }
    if a { println!(); if b {} }
    if a { if b {} // keep
    }
}
#[allow(clippy::collapsible_if)]
fn allowed(a: bool, b: bool) { if a { (if b {}) } }
#[deny(clippy::collapsible_if)]
fn denied(a: bool, b: bool) {
    if a { (if b {}) }
}
fn main() {}
