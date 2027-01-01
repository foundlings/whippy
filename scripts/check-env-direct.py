"""Compare standard option_env method calls and ignored alternatives."""
from ordered_controls import reversal

SOURCE = """#![warn(clippy::option_env_unwrap)]
use std::option_env as lookup;
fn main() {
    let _ = option_env!("PATH").unwrap();
    let _ = std::option_env!("PATH").expect("path");
    let _ = core::option_env!("PATH").unwrap();
    let _ = ::std::option_env!("PATH").unwrap();
    let _ = lookup!("PATH").unwrap();
    let _ = option_env!("PATH").unwrap_or("");
    let saved = option_env!("PATH");
    let _ = saved.unwrap();
    #[allow(clippy::option_env_unwrap)]
    let _ = option_env!("PATH").unwrap();
    macro_rules! other { () => { Some("value") }; }
    let _ = other!().unwrap();
    let _ = option_env!("MISSING_WHIPPY").expect("missing");
    macro_rules! option_env { ($x:literal) => { Some($x) }; }
    let _ = option_env!("PATH").unwrap();
}
"""

if __name__ == "__main__":
    changed = SOURCE.replace('.unwrap()', '.unwrap_or("")').replace('.expect("path")', '.unwrap_or("")')
    changed = changed.replace('.expect("missing")', '.unwrap_or("")')
    for level in ("warn", "deny"):
        reversal("clippy::option_env_unwrap", SOURCE.replace("warn", level), (4, 16, 18),
                 changed.replace("warn", level))
