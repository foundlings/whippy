#![allow(dead_code)]
#![warn(clippy::format_in_format_args)]

#[clippy::format_args]
macro_rules! conditional_output {
    ($enabled:expr, $($arguments:tt)*) => {{
        if $enabled {
            println!($($arguments)*)
        }
    }};
}

fn nested_formats() {
    conditional_output!(true, "error: {}", format!("failed at {}", 1));
    conditional_output!(true, "{{}} {}", format!(r#"raw \"{}\""#, 2));
    conditional_output!(true, r#"{}"#, format!("escaped {{}} {}", 3));
    conditional_output!(true, "{} {}", 4, format!("multi {}", 5));
    conditional_output!(true, "{}", format!("repeated {} {0}", 6));
    conditional_output!(true, "{:>8}", format!("formatted {}", 7));
    conditional_output!(true, "{}", format_args!("already borrowed"));
}

macro_rules! unmarked_output {
    ($enabled:expr, $($arguments:tt)*) => {{ if $enabled { println!($($arguments)*) } }};
}

#[clippy::format_args]
macro_rules! non_forwarding_output {
    ($enabled:expr, $($arguments:tt)*) => {{ if $enabled { /* println!($($arguments)*) */ println!("constant") } }};
}

#[clippy::format_args]
macro_rules! shadowed_output {
    ($enabled:expr, $($arguments:tt)*) => {{ if $enabled { println!($($arguments)*) } }};
}

fn quiet_controls() {
    unmarked_output!(true, "{}", format!("unmarked {}", 8));
    non_forwarding_output!(true, "{}", format!("not forwarded {}", 9));
    conditional_output!(true, "{:?}", format!("debug only {}", 10));
    #[allow(clippy::format_in_format_args)]
    fn suppressed() {
        conditional_output!(true, "{}", format!("suppressed {}", 11));
    }
    macro_rules! shadowed_output {
        ($enabled:expr, $($arguments:tt)*) => {{ if $enabled { println!("shadowed") } }};
    }
    shadowed_output!(true, "{}", format!("shadowed {}", 12));
}

fn main() {}
