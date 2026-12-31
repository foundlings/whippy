#![deny(clippy::rc_buffer)]
#![allow(dead_code)]

use std::{
    ffi::OsString,
    path::PathBuf,
    rc::Rc,
    sync::{Arc, Mutex},
    cell::RefCell,
};

struct RcFields {
    text: Rc<String>, // lint-error
    path: Rc<PathBuf>, // lint-error
    bytes: Rc<Vec<u8>>, // lint-error
    os: Rc<OsString>, // lint-error
}

struct ArcFields {
    text: Arc<String>, // lint-error
    path: Arc<PathBuf>, // lint-error
    bytes: Arc<Vec<u8>>, // lint-error
    os: Arc<OsString>, // lint-error
}

fn rc_text(_: Rc<String>) {} // lint-error
fn rc_path(_: Rc<PathBuf>) {} // lint-error
fn rc_bytes(_: Rc<Vec<u8>>) {} // lint-error
fn rc_os(_: Rc<OsString>) {} // lint-error
fn arc_text(_: Arc<String>) {} // lint-error
fn arc_path(_: Arc<PathBuf>) {} // lint-error
fn arc_bytes(_: Arc<Vec<u8>>) {} // lint-error
fn arc_os(_: Arc<OsString>) {} // lint-error

fn qualified_rc(_: std::rc::Rc<Vec<u8>>) {} // lint-error
fn qualified_arc(_: std::sync::Arc<Vec<u8>>) {} // lint-error

fn non_buffers(_: Rc<u8>, _: Arc<[u8]>, _: Rc<RefCell<String>>, _: Arc<Mutex<String>>) {}

fn body_only() {
    let _: Rc<String> = Rc::new(String::new());
}

type SharedText = Rc<String>;
trait UsesSharedText { fn use_text(&self, value: SharedText); }

struct Implementor;
impl UsesSharedText for Implementor {
    fn use_text(&self, _: SharedText) {}
}

pub struct Exported {
    pub value: Rc<String>,
}

#[allow(clippy::rc_buffer)]
struct LocallyAllowed {
    value: Arc<String>,
}

mod shadowed {
    struct String;
    struct Rc<T>(T);
    struct Custom { value: Rc<String> }
}

fn main() {}
