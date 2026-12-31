#![warn(clippy::panicking_unwrap)]
#![allow(dead_code, unused_must_use)]

fn println_cases(option: Option<u8>, result: Result<u8, u8>) {
    if option.is_none() { println!("{:?}", option.unwrap()); } // panic
    if option.is_some() {} else { println!("{:?}", option.unwrap()); } // panic
    if result.is_err() { println!("{:?}", result.unwrap()); } // panic
    if result.is_ok() {} else { println!("{:?}", result.unwrap()); } // panic
    if option.is_some() { println!("{:?}", option.unwrap()); } // quiet
    if option.is_none() {} else { println!("{:?}", option.unwrap()); } // quiet
    if result.is_ok() { println!("{:?}", result.unwrap()); } // quiet
    if result.is_err() {} else { println!("{:?}", result.unwrap()); } // quiet
}

fn print_cases(option: Option<u8>, result: Result<u8, u8>) {
    if option.is_none() { print!("{:?}", option.unwrap()); } // panic
    if option.is_some() {} else { print!("{:?}", option.unwrap()); } // panic
    if result.is_err() { print!("{:?}", result.unwrap()); } // panic
    if result.is_ok() {} else { print!("{:?}", result.unwrap()); } // panic
    if option.is_some() { print!("{:?}", option.unwrap()); } // quiet
    if option.is_none() {} else { print!("{:?}", option.unwrap()); } // quiet
    if result.is_ok() { print!("{:?}", result.unwrap()); } // quiet
    if result.is_err() {} else { print!("{:?}", result.unwrap()); } // quiet
}

fn eprintln_cases(option: Option<u8>, result: Result<u8, u8>) {
    if option.is_none() { eprintln!("{:?}", option.unwrap()); } // panic
    if option.is_some() {} else { eprintln!("{:?}", option.unwrap()); } // panic
    if result.is_err() { eprintln!("{:?}", result.unwrap()); } // panic
    if result.is_ok() {} else { eprintln!("{:?}", result.unwrap()); } // panic
    if option.is_some() { eprintln!("{:?}", option.unwrap()); } // quiet
    if option.is_none() {} else { eprintln!("{:?}", option.unwrap()); } // quiet
    if result.is_ok() { eprintln!("{:?}", result.unwrap()); } // quiet
    if result.is_err() {} else { eprintln!("{:?}", result.unwrap()); } // quiet
}

fn eprint_cases(option: Option<u8>, result: Result<u8, u8>) {
    if option.is_none() { eprint!("{:?}", option.unwrap()); } // panic
    if option.is_some() {} else { eprint!("{:?}", option.unwrap()); } // panic
    if result.is_err() { eprint!("{:?}", result.unwrap()); } // panic
    if result.is_ok() {} else { eprint!("{:?}", result.unwrap()); } // panic
    if option.is_some() { eprint!("{:?}", option.unwrap()); } // quiet
    if option.is_none() {} else { eprint!("{:?}", option.unwrap()); } // quiet
    if result.is_ok() { eprint!("{:?}", result.unwrap()); } // quiet
    if result.is_err() {} else { eprint!("{:?}", result.unwrap()); } // quiet
}

fn format_cases(option: Option<u8>, result: Result<u8, u8>) {
    if option.is_none() { _ = format!("{:?}", option.unwrap()); } // panic
    if option.is_some() {} else { _ = format!("{:?}", option.unwrap()); } // panic
    if result.is_err() { _ = format!("{:?}", result.unwrap()); } // panic
    if result.is_ok() {} else { _ = format!("{:?}", result.unwrap()); } // panic
    if option.is_some() { _ = format!("{:?}", option.unwrap()); } // quiet
    if option.is_none() {} else { _ = format!("{:?}", option.unwrap()); } // quiet
    if result.is_ok() { _ = format!("{:?}", result.unwrap()); } // quiet
    if result.is_err() {} else { _ = format!("{:?}", result.unwrap()); } // quiet
}

fn different_bindings(guard: Option<u8>, other: Option<u8>) {
    if guard.is_some() {} else { println!("{:?}", other.unwrap()); }
}

struct Custom;
impl Custom {
    fn is_none(&self) -> bool { true }
    fn unwrap(&self) -> u8 { 0 }
}

fn custom_method(value: Custom) {
    if value.is_none() { println!("{:?}", value.unwrap()); }
}

fn mutable_after_check(mut value: Option<u8>) {
    if value.is_some() {
        value = None;
        println!("{:?}", value.unwrap());
    }
}

#[allow(clippy::panicking_unwrap)]
fn allowed(value: Option<u8>) {
    if value.is_none() { println!("{:?}", value.unwrap()); }
}

#[expect(clippy::panicking_unwrap, reason = "the control exercises a scoped expectation")]
fn expected(value: Option<u8>) {
    if value.is_none() { println!("{:?}", value.unwrap()); }
}

mod shadow {
    macro_rules! println { ($($tokens:tt)*) => {}; }
    pub fn quiet(value: Option<u8>) {
        if value.is_none() { println!("{:?}", value.unwrap()); }
    }
}

fn edit_receiver(value: Option<u8>, other: Option<u8>) {
    if value.is_some() {} else { println!("{:?}", value.unwrap()); } // edit
    let _ = other;
}

fn main() {}
