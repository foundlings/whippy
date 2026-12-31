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
    conditional_output!(true, "{} {0}", format!("repeated {}", 6));
    conditional_output!(true, "{:>8}", format!("formatted {}", 7));
    conditional_output!(true, "{}", format_args!("already borrowed"));
}
