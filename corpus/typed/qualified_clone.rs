#![allow(dead_code)]

#[derive(Clone, Copy)]
struct Derived(u32);

fn qualified<T: Copy>(number: u32, item: Derived, value: T, reference: &&u32, ptr: &mut u32) {
    let _ = Clone::clone(&number);
    let _ = u32::clone(&number);
    let _ = <u32 as Clone>::clone(&number);
    let _ = <Derived as Clone>::clone(&item);
    let _ = T::clone(&value);
    let _ = <T as Clone>::clone(&value);
    let _ = Clone::clone(reference);
    let _ = <&u32 as Clone>::clone(reference);
    let _ = Clone::clone(&*ptr);
    let _ = Clone::clone(&number).rotate_left(1);
    let _ = number.clone().rotate_left(1);
    let _ = Clone::clone(&[number])[0];
    let _ = Clone::clone(&item).0;
}

#[deny(clippy::clone_on_copy)]
fn fallible(value: &Option<u32>) -> Option<u32> {
    Some(<Option<u32> as Clone>::clone(value)?)
}

trait Custom {
    fn clone(&self) -> u32;
}

impl Custom for Derived {
    fn clone(&self) -> u32 { self.0 }
}

struct Inherent;

impl Inherent {
    fn clone(&self) -> u32 { 0 }
}

fn quiet(item: Derived, owned: String, letter: char, number: u32) {
    let _ = Clone::clone(&owned);
    let _ = <Derived as Custom>::clone(&item);
    let _ = Inherent::clone(&Inherent);
    Clone::clone(&letter).make_ascii_uppercase();
    letter.clone().make_ascii_uppercase();
    let _ = &Clone::clone(&number);
    let _ = &mut Clone::clone(&number);
    let ref _kept = Clone::clone(&number);
}

#[allow(clippy::clone_on_copy)]
fn allowed(number: u32) {
    let _ = Clone::clone(&number);
}

macro_rules! generated {
    () => { Clone::clone(&3) };
}

fn main() {
    let _ = generated!();
}

impl Derived {
    fn get(&self) -> u32 { self.0 }
    fn change(&mut self) { self.0 = 0; }
}

fn receivers(item: Derived, array: [u32; 1]) {
    let _ = Clone::clone(&item).get();
    let _ = (Clone::clone(&item)).get();
    Clone::clone(&item).change();
    Clone::clone(&array)[0] = 1;
}
