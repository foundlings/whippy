//! Cargo supplies test and feature. Keep the remaining built-ins aligned with
//! https://doc.rust-lang.org/rustc/check-cfg.html#well-known-names-and-values.
use crate::cfg_declarations::{Declarations, Unrecognized};
use ra_ap_syntax::TextRange;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

static LINT: Lint<'static> = Lint {
    name: "unexpected_cfgs",
    groups: &[],
    default: Level::Warn,
};

fn known(name: &str) -> bool {
    matches!(
        name,
        "test"
            | "feature"
            | "clippy"
            | "debug_assertions"
            | "doc"
            | "doctest"
            | "docsrs"
            | "fmt_debug"
            | "miri"
            | "overflow_checks"
            | "panic"
            | "proc_macro"
            | "relocation_model"
            | "rust_analyzer"
            | "rustfmt"
            | "sanitize"
            | "sanitizer_cfi_generalize_pointers"
            | "sanitizer_cfi_normalize_integers"
            | "target_abi"
            | "target_arch"
            | "target_endian"
            | "target_env"
            | "target_family"
            | "target_object_format"
            | "target_feature"
            | "target_has_atomic"
            | "target_has_atomic_primitive_alignment"
            | "target_has_atomic_load_store"
            | "target_os"
            | "target_pointer_width"
            | "target_thread_local"
            | "target_vendor"
            | "ub_checks"
            | "contract_checks"
            | "unix"
            | "windows"
    )
}

pub enum Vocabulary {
    Declared(Declarations),
    BuildScript,
    Unrecognized,
}

impl Vocabulary {
    #[must_use]
    pub fn declared<'a>(declarations: &[String], features: impl Iterator<Item = &'a str>) -> Self {
        match Declarations::parse(declarations, features) {
            Ok(declared) => Self::Declared(declared),
            // Neither invalid syntax nor an unsupported declaration proves a closed set.
            Err(Unrecognized::Syntax | Unrecognized::Form | Unrecognized::InvalidString) => {
                Self::Unrecognized
            },
        }
    }

    #[must_use]
    pub fn check(
        &self,
        spelling: &str,
        value: Option<&str>,
        range: TextRange,
    ) -> Option<Candidate> {
        let Self::Declared(declared) = self else {
            return None;
        };
        let name = spelling.strip_prefix("r#").unwrap_or(spelling);
        let message = if name == "feature" && !declared.permits_feature(value) {
            "unexpected `cfg` condition value"
        } else if name == "docsrs" && !declared.permits_docsrs_value(value) {
            "unexpected `cfg` condition value"
        } else if !known(name) && !declared.permits_name(name) {
            "unexpected `cfg` condition name"
        } else {
            return None;
        };
        Some(Candidate {
            lint: &LINT,
            range,
            message,
        })
    }
}

#[cfg(test)]
#[path = "tests/unexpected_cfgs.rs"]
mod tests;
