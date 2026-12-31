#![warn(clippy::debug_assert_with_mut_call)]
#![allow(dead_code, unused_mut, unused_variables)]

fn unresolved_call() {
    debug_assert!(unresolved_receiver.touch());
}

fn main() {}
