#![warn(clippy::or_fun_call)]
#![allow(dead_code)]

use std::time::Duration;

fn make<T>() -> T {
    loop {}
}

struct FakeDefault;
impl FakeDefault {
    fn default() -> Self {
        Self
    }
}

struct Foo;
impl Foo {
    fn new() -> Self {
        Self
    }
}

struct FakeContainer;
impl FakeContainer {
    fn unwrap_or(self, fallback: FakeDefault) -> FakeDefault {
        fallback
    }
}

fn number() -> u8 {
    9
}

fn identity(value: u8) -> u8 {
    value
}

fn optional() -> Option<u8> {
    Some(9)
}

fn successful() -> Result<u8, ()> {
    Ok(9)
}

fn control_return(option: Option<u8>) -> u8 {
    option.unwrap_or({
        if option.is_some() {
            return 1;
        }
        number()
    }) // quiet
}

fn generic_call<T>(option: Option<T>, fallback: impl FnOnce() -> T) {
    option.unwrap_or(fallback()); // hit
}

struct LocalBuffer;
impl LocalBuffer {
    const fn with_capacity(_: usize) -> Self {
        Self
    }
}

fn main() {
    None::<LocalBuffer>.unwrap_or(LocalBuffer::with_capacity(12)); // quiet
    let with_constructor = Some(vec![1_u8]);
    with_constructor.unwrap_or(make()); // hit

    let with_capacity = Some(vec![1_u8]);
    with_capacity.unwrap_or(Vec::with_capacity(12)); // hit

    let result_constructor: Result<Vec<u8>, ()> = Ok(vec![1]);
    result_constructor.unwrap_or(make()); // hit

    let result_capacity: Result<Vec<u8>, ()> = Ok(vec![1]);
    result_capacity.unwrap_or(Vec::with_capacity(12)); // hit

    None::<FakeDefault>.unwrap_or(<FakeDefault>::default()); // hit
    None::<Foo>.unwrap_or(Foo::new()); // hit

    Some(String::from("a")).or(Some(String::from("b"))); // hit

    let option_number = Some(4_u8);
    option_number.map_or(number(), |value| value); // hit
    option_number.map_or(number(), identity); // hit

    let result_number: Result<u8, ()> = Ok(4);
    result_number.map_or(number(), |value| value); // hit
    result_number.map_or(number(), identity); // hit

    let mut slot = Some(42_u8);
    slot.get_or_insert(number()); // hit
    option_number.ok_or(number()); // hit
    result_number.or(successful()); // hit
    option_number.and(optional()); // hit
    result_number.and(successful()); // hit

    let nested = Some(Some(1_u8));
    nested.unwrap_or(Some(2)); // quiet
    Some(1_u64).unwrap_or(0); // quiet
    Some(1.0_f64).unwrap_or(0.0); // quiet
    Some("foo").unwrap_or(""); // quiet
    None::<Vec<u8>>.unwrap_or(Vec::new()); // quiet
    None::<u64>.unwrap_or(u64::default()); // quiet
    Some(Duration::from_secs(1)).unwrap_or(Duration::from_secs(5)); // quiet

    FakeContainer.unwrap_or(FakeDefault::default()); // quiet

    #[allow(clippy::or_fun_call)]
    {
        None::<Foo>.unwrap_or(Foo::new()); // quiet
    }

    let _ = control_return(Some(1));
}
