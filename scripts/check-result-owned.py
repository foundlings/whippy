"""Compare resolved byte-slice Result conversions against the pinned driver."""
from ordered_controls import reversal

LINT = "clippy::option_if_let_else"
SOURCE = """#![allow(dead_code)]
#![warn(clippy::option_if_let_else)]
fn matched(input: Result<&[u8], &[u8]>) -> Vec<u8> {
    match input { Ok(bytes) => bytes.to_owned(), Err(_) => Vec::new() }
}
fn conditional(input: Result<&[u8], &[u8]>) -> Vec<u8> {
    if let Ok(bytes) = input { bytes.to_owned() } else { Vec::new() }
}
fn guarded(input: Result<&[u8], &[u8]>) -> Vec<u8> {
    match input { Ok(bytes) if !bytes.is_empty() => bytes.to_owned(), _ => Vec::new() }
}
fn uses_error(input: Result<&[u8], &[u8]>) -> Vec<u8> {
    match input { Ok(bytes) => bytes.to_owned(), Err(e) => e.to_owned() }
}
mod custom {
    enum Other<T> { Ok(T), Err(()) }
    use Other::*;
    fn shadow(input: Other<&[u8]>) -> Vec<u8> {
        match input { Ok(bytes) => bytes.to_owned(), Err(_) => Vec::new() }
    }
}
fn main() {}
"""

if __name__ == "__main__":
    reversal(LINT, SOURCE, (4, 7), SOURCE.replace("warn(", "allow("),
             applicability="MaybeIncorrect")
