//! Layout controls

#![allow(dead_code, unused_assignments)]

#[inline]
// This comment is part of the leading trivia.

fn detached_attribute() {}

#[inline]
/* A blank line inside a comment is not a source gap.

*/
fn attached_attribute() {}

/// First line of docs.
/// Last line of docs.

// The item is intentionally separated.
fn detached_docs() {}

/// Another description.
/* This block comment contains a blank line.

*/
fn attached_docs() {}

fn layout(mut number: i32, ready: bool) {
    number =- 7;
    number = -7;
    if number <=- 8 {}
    if number <=-8 {}
    if ready && !false {}
    if ready { detached_attribute(); } if !ready { attached_attribute(); }
    if ready { detached_docs(); } /* boundary */ { attached_docs(); }
    if ready {}
    if !ready {}
    if ready {} else
    if number == 7 {}
    if ready {} else
    /* deliberate separation */
    {}
    if ready {}
    else
    {}
    let _ = [
        10 // The minus belongs to the next intended element.
        -2,
        9,
    ];
    let _ = [
        10,
        -2,
        9,
    ];
    let _ = [
        10
            -2,
        9,
    ];
}

fn main() {}
