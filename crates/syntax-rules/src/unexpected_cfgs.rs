//! Cargo supplies test and feature. Keep the remaining built-ins aligned with
//! https://doc.rust-lang.org/rustc/check-cfg.html#well-known-names-and-values.
use std::collections::BTreeSet;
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
    Declared(BTreeSet<String>),
    Any,
    BuildScript,
    Unrecognized,
}

fn identifier(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == b'_')
        && bytes.all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

impl Vocabulary {
    #[must_use]
    pub fn declared(declarations: &[String]) -> Self {
        let mut names = BTreeSet::new();
        for declaration in declarations {
            let Some(list) = declaration
                .trim()
                .strip_prefix("cfg(")
                .and_then(|s| s.strip_suffix(')'))
            else {
                return Self::Unrecognized;
            };
            if list.trim() == "any()" {
                return Self::Any;
            }
            let mut rest = list.trim();
            while !rest.is_empty() {
                // Values are outside the name comparison. Only a final values
                // group can follow a list of declared names.
                if rest.starts_with("values(") && rest.ends_with(')') {
                    break;
                }
                let (name, next) = rest.split_once(',').unwrap_or((rest, ""));
                let name = name.trim();
                if !identifier(name) {
                    return Self::Unrecognized;
                }
                names.insert(name.to_owned());
                rest = next.trim();
            }
        }
        Self::Declared(names)
    }

    #[must_use]
    pub fn check(&self, spelling: &str, range: TextRange) -> Option<Candidate> {
        let Self::Declared(names) = self else {
            return None;
        };
        let name = spelling.strip_prefix("r#").unwrap_or(spelling);
        (!known(name) && !names.contains(name)).then_some(Candidate {
            lint: &LINT,
            range,
            message: "unexpected `cfg` condition name",
        })
    }
}

#[cfg(test)]
#[path = "tests/unexpected_cfgs.rs"]
mod tests;
