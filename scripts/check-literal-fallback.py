"""Compare or_fun_call string cases against pinned Clippy."""
from ordered_controls import reversal

SOURCE = """#![deny(clippy::or_fun_call)]
fn text(value: Option<String>) -> usize {
    value.unwrap_or("empty".to_string()).len()
}
fn known() -> usize {
    Some(String::from("value")).unwrap_or("none".to_string()).len()
}
fn cheap(value: Option<&str>) -> &str { value.unwrap_or("ok") }
fn main() {}
struct Custom;
impl Custom { fn unwrap_or(self, other: String) -> String { other } }
fn local() { let _ = Custom.unwrap_or("ok".to_string()); }
fn default_value(value: Option<String>) -> String { value.unwrap_or("".to_string()) }
"""

if __name__ == "__main__":
    reversal("clippy::or_fun_call", SOURCE, (3, 6, 13), SOURCE.replace("deny(", "allow("),
             applicability="HasPlaceholders")
