#![warn(clippy::unnecessary_trailing_comma)]
#![allow(dead_code, clippy::nonstandard_macro_braces)]

fn main() {
    println!(concat!("left", "right"),); // lint-warning
    println!("plain",); // lint-warning
    std::println!("qualified"  , ); // lint-warning
    println!{"braced",}; // lint-warning
    println!["bracketed",]; // lint-warning
    println!(
        "earlier line break {}",
        1,); // lint-warning
}

#[allow(clippy::unnecessary_trailing_comma)]
fn locally_allowed() {
    println!("allowed",);
}

#[deny(clippy::unnecessary_trailing_comma)]
fn locally_denied() {
    println!("denied",); // lint-error
}

fn local_shadow() {
    macro_rules! println {
        ($($tokens:tt)*) => { () };
    }
    println!("shadowed",);
}

macro_rules! generated_println {
    () => {
        println!("generated",);
    };
}

fn quiet_shapes() {
    println!("no trailing comma");
    println!("comma, inside literal");
    println!("comment before close", /* trailing comma, */);
    println!("line break before comma"
        ,);
    println!("line break after comma",
    );
    generated_println!();
}
