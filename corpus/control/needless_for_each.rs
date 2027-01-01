#![allow(dead_code, unused_variables)]
#![warn(clippy::needless_for_each)]

use std::collections::HashMap;

fn positives(values: Vec<i32>, mut map: HashMap<i32, i32>) {
    values.iter().for_each(|value| { let _ = value; });
    let consuming = vec![4, 9];
    consuming.into_iter().for_each(|value| { let _ = value; });
    [1, 2].iter().for_each(|value| { let _ = value; });
    map.iter().for_each(|(key, value)| { let _ = key + value; });
    map.iter_mut().for_each(|(key, value)| { *value += *key; });
    map.keys().for_each(|key| { let _ = key; });
    map.values().for_each(|value| { let _ = value; });
    make_values().iter().for_each(|value| { let _ = value; });
    values.iter().for_each(|value| _ = value);
    values.iter().for_each(|value| consume(value));
    values.iter().for_each(|value| println!("{value}"));
    values.iter().for_each(|value| { if *value == 0 { return; } });
}

fn quiet(values: Vec<i32>) {
    fn custom(_: impl Fn(&i32)) {}
    struct Wrapped(Vec<i32>);
    impl Wrapped { fn iter(&self) -> std::slice::Iter<'_, i32> { self.0.iter() } }
    let wrapped = Wrapped(values.clone());
    fn callback(_: &i32) {}
    values.iter().for_each(callback);
    wrapped.iter().for_each(|value| { let _ = value; });
    values.iter().chain(values.iter()).for_each(|value| { let _ = value; });
    values.as_slice().iter().for_each(|value| { let _ = value; });
    match 1 { _ => values.iter().for_each(|value| { let _ = value; }) }
    let _ = values.iter().for_each(|value| { let _ = value; });
    values.iter().for_each(|value| unsafe { let _ = value; });
    values.iter().for_each(|value| { for _ in 0..1 { if *value == 0 { return; } } });
}

fn unfixable(mut count: i32) {
    let values = Vec::<i32>::new();
    values.iter().for_each(|value| {
        if *value == 10 { return; } else { let _ = value; }
    });
    [].iter().for_each(move |_: &i32| { count += 1; });
    [1i32].iter().for_each(move |_: &i32| { count += 1; });
}

fn make_values() -> Vec<i32> { Vec::new() }
fn consume(_: &i32) {}
fn main() {}
