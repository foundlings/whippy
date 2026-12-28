//! Observable conventions that differ between reference tools.
use whippy_syntax_rules::too_many_arguments::Anchor;
use crate::diagnostic::{Code, Severity};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Native,
    Clippy,
    Nagz,
}

impl Profile {
    pub fn parse(argument: &std::ffi::OsStr) -> Option<Self> {
        match argument.to_str()? {
            "--compat=clippy" => Some(Self::Clippy),
            "--compat=nagz" => Some(Self::Nagz),
            _ => None,
        }
    }

    pub fn argument_anchor(self) -> Anchor {
        match self {
            Self::Native | Self::Clippy => Anchor::Declaration,
            Self::Nagz => Anchor::Name,
        }
    }

    pub fn fails(self, code: Code) -> bool {
        match self {
            Self::Native => true,
            Self::Clippy | Self::Nagz => !matches!(code, Code::Lint(_, Severity::Warning)),
        }
    }
}
