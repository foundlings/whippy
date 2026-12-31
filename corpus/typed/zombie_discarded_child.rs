#![warn(clippy::zombie_processes)]

use std::process::{Child, Command};

fn child() -> Child {
    Command::new("true").spawn().expect("spawn child")
}

pub fn discard_call() {
    child(); // lint
}

pub fn discard_inside_initializer() {
    let value = {
        child(); // lint
        7
    };
    let _ = value;
}

pub fn discard_wildcard() {
    let _ = child(); // lint
}

pub fn wait_call() {
    let _ = child().wait(); // quiet: the Child is waited on directly
}

pub fn wait_with_output_call() {
    let _ = child().wait_with_output(); // quiet: consuming wait
}

pub fn return_call() -> Child {
    child() // quiet: caller receives the Child
}

pub fn unrelated_call() {
    ordinary(); // quiet: does not return Child
}

fn ordinary() {}

mod local_child {
    struct Child;

    fn child() -> Child {
        Child
    }

    pub fn discard_call() {
        child(); // quiet: local Child is not std::process::Child
    }
}

fn main() {}
