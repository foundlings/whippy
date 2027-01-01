"""Compare forwarded and discarded optional environment expressions."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::option_env_unwrap)]
macro_rules! wrap { ($expr:expr) => { $expr }; }
macro_rules! discard { ($expr:expr) => { "ignored" }; }
macro_rules! unrelated { () => { Some("value") }; }
fn main() {
    let _ = wrap!(option_env!("PATH").unwrap());
    let _ = wrap!(option_env!("WHIPPY_TEST").expect("missing"));
    let _ = discard!(option_env!("PATH").unwrap());
    let _ = wrap!(unrelated!().unwrap());
    let _ = wrap!(option_env!("PATH").unwrap_or(""));
    #[allow(clippy::option_env_unwrap)]
    let _ = wrap!(option_env!("PATH").unwrap());
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("=> { $expr }", '=> { "discarded" }')
    reversal("clippy::option_env_unwrap", SOURCE, (6, 7), changed)
