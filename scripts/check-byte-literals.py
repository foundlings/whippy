"""Compare byte-string suggestions for borrowed and owned conversions."""
from ordered_controls import reversal

LINT = "clippy::string_lit_as_bytes"
SOURCE = r'''#![warn(clippy::string_lit_as_bytes)]
fn main() {
    let _ = "abc".as_bytes();
    let _ = r#"raw"#.as_bytes();
    let _ = "a\nb".as_bytes();
    let _ = "owned".to_owned().into_bytes();
    let _ = "convert".to_string().into_bytes();
    let _ = "12345678901234567890123456789012".as_bytes();
    let _ = "123456789012345678901234567890123".as_bytes();
    let _ = "é".as_bytes();
    let _ = "ß".to_owned().into_bytes();
    match "x".as_bytes() { b"abc" => (), _ => () }
    #[allow(clippy::string_lit_as_bytes)]
    let _ = "ignored".as_bytes();
}
'''

if __name__ == "__main__":
    changed = SOURCE.replace('"abc".as_bytes()', 'b"abc"')
    reversal(LINT, SOURCE, (3, 4, 5, 6, 7, 8), changed, (4, 5, 6, 7, 8), applicability="MachineApplicable")
