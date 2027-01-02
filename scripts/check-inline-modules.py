"""Compare inline_modules with the pinned driver."""
from ordered_controls import reversal

LINT = "clippy::inline_modules"
SOURCE = """#![deny(clippy::inline_modules)]
mod outer {
    pub mod inner { pub fn work() {} }
}
pub mod empty {}
#[allow(clippy::inline_modules)]
mod quiet {}
#[cfg(any())]
mod disabled {}
#[cfg(test)]
mod tests { mod nested {} }
fn main() {}
"""


if __name__ == "__main__":
    reversal(LINT, SOURCE, (2, 3, 5), SOURCE.replace("deny(", "allow("),
             applicability=None)
