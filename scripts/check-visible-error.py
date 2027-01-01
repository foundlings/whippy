"""Compare name spans for visible standard Error implementations."""
from ordered_controls import reversal

LINT = "clippy::error_impl_error"
SOURCE = """#![warn(clippy::error_impl_error)]
mod concrete {
    #[derive(Debug)]
    pub(super) struct Error;
    impl std::fmt::Display for Error {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str("error") }
    }
    impl std::error::Error for Error {}
}
mod alias { pub type Error = std::fmt::Error; }
mod private { type Error = std::fmt::Error; }
mod restricted { pub(self) type Error = std::fmt::Error; }
mod unrelated { pub type Error = u8; }
mod custom {
    pub struct Error;
    mod own { pub trait Error {} }
    impl own::Error for Error {}
}
mod quiet { #[allow(clippy::error_impl_error)] pub type Error = std::fmt::Error; }
fn main() {}
"""

if __name__ == "__main__":
    changed = SOURCE.replace("pub(super)", "pub(self)")
    reversal(LINT, SOURCE, (4, 10), changed, (10,))
