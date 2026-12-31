#![warn(clippy::debug_assert_with_mut_call)]
#![allow(dead_code, unused_mut, unused_variables)]

struct Item;

impl Item {
    fn touch(&mut self) -> bool { true }
    fn peek(&self) -> bool { true }
}

fn shared(_: &i32) -> bool { true }
fn mutate(_: &mut i32) -> bool { true }
fn value_mut(_: &mut i32) -> i32 { 0 }

fn positives() {
    let mut value = 0;
    let mut item = Item;
    let mut values = vec![0, 1];

    debug_assert!(mutate(&mut value)); // hit:mutate
    let reference = &mut value;
    debug_assert!(!mutate(reference)); // hit:mutate

    debug_assert_eq!(0, value_mut(&mut value)); // hit:value_mut
    debug_assert_eq!(value_mut(&mut value), 0); // hit:value_mut
    debug_assert_ne!(1, value_mut(&mut value)); // hit:value_mut
    debug_assert_ne!(value_mut(&mut value), 1); // hit:value_mut

    debug_assert!(item.touch()); // hit:item
    debug_assert_eq!(values.pop(), Some(0)); // hit:values
    debug_assert_eq!(values.pop().unwrap(), 0); // hit:values
    debug_assert!(!shared(&value)); // clean:shared

    debug_assert!(!shared(&value_mut(&mut value))); // hit:value_mut
    debug_assert!({ mutate(&mut value); true }); // hit:mutate
    debug_assert!((|| { mutate(&mut value); true })()); // hit:mutate
}

fn quiet_controls() {
    let mut value = 0;
    let values = [1, 2];

    debug_assert!(shared(&value)); // clean:shared
    debug_assert!(values[0] == 1); // clean:indexing
    debug_assert!(true, "{}", mutate(&mut value)); // clean:format
    let _ = mutate(&mut value); // clean:outside

    macro_rules! debug_assert {
        ($condition:expr) => {{ let _ = $condition; }};
    }
    debug_assert!(mutate(&mut value)); // clean:shadowed
}

#[allow(clippy::debug_assert_with_mut_call)]
fn locally_allowed() {
    let mut value = 0;
    debug_assert!(mutate(&mut value)); // clean:allowed
}

fn main() {}
