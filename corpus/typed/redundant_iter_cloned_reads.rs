#![allow(dead_code)]
#![warn(clippy::redundant_iter_cloned)]

fn map_read(values: Vec<String>) {
    let _ = values.iter().cloned().map(|item| item.len()); // hit
}

fn for_each_read(values: Vec<String>) {
    values.iter().cloned().for_each(|item| assert!(!item.is_empty())); // hit
}

fn all_read(values: Vec<String>) {
    let _ = values.iter().cloned().all(|item| item.len() == 1); // hit
}

fn any_read(values: Vec<String>) {
    let _ = values.iter().cloned().any(|item| item.len() == 1); // hit
}

fn async_capture_of_derived_value(values: Vec<String>) {
    let _ = values.iter().cloned().map(|item| { let derived = item.len(); async move { derived } }); // hit
}

fn move_capture_of_derived_value(values: Vec<String>) {
    let _: Vec<_> = values.iter().cloned().map(|item| { let derived = item.len(); move || derived }).collect(); // hit
}

fn ownership_controls(values: Vec<String>) {
    let _ = values.iter().cloned().map(|item| item + "!"); // quiet
    let _ = values.iter().cloned().map(|item| move || item.len()); // quiet
    let _ = values.iter().cloned().map(|item| async move { item.len() }); // quiet
    let _ = values.iter().cloned().for_each(|mut item| item.push('!')); // quiet
}

struct Custom;

impl Custom {
    fn cloned(self) -> Self {
        self
    }

    fn map<F>(self, _callback: F) -> Self
    where
        F: FnOnce(u8) -> u8,
    {
        self
    }
}

fn custom_iterator_control() {
    let _ = Custom.cloned().map(|item| item); // quiet
}

#[allow(clippy::redundant_iter_cloned)]
fn allowed(values: Vec<String>) {
    let _ = values.iter().cloned().map(|item| item.len()); // quiet
}

#[expect(clippy::redundant_iter_cloned)]
fn expected(values: Vec<String>) {
    let _ = values.iter().cloned().map(|item| item.len()); // quiet
}

fn main() {}
