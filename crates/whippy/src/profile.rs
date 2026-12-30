//! Observable conventions that differ between reference tools.
use whippy_evidence::{CastModel, ForwardingModel};
use whippy_resolved_rules::default_numeric_fallback::ClosurePolicy;
use whippy_syntax_rules::too_many_arguments::Anchor;
use crate::diagnostic::{Code, Severity};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Native,
    Clippy,
    Nagz,
}

impl Profile {
    pub(crate) fn configure_levels(self, levels: &mut whippy_levels::Levels) {
        if self == Self::Nagz {
            levels.restrict_defaults(nagz_recognizes);
            levels.set_group_forbid(whippy_levels::GroupForbid::SourceOverridable);
            levels.restrict_groups(|group, name| {
                !matches!(
                    group,
                    "clippy::pedantic" | "clippy::restriction" | "clippy::all"
                ) || nagz_recognizes(name)
            });
        }
    }
    pub fn parse(argument: &std::ffi::OsStr) -> Option<Self> {
        match argument.to_str()? {
            "--compat=clippy" => Some(Self::Clippy),
            "--compat=nagz" => Some(Self::Nagz),
            _ => None,
        }
    }

    pub fn numeric_closures(self) -> ClosurePolicy {
        match self {
            Self::Native | Self::Nagz => ClosurePolicy::Independent,
            Self::Clippy => ClosurePolicy::Clippy,
        }
    }

    pub fn forwarding(self) -> ForwardingModel {
        match self {
            Self::Native | Self::Nagz => ForwardingModel::Conservative,
            Self::Clippy => ForwardingModel::Clippy,
        }
    }

    pub fn mask_verdict(self) -> whippy_resolved_rules::bad_bit_mask::Verdict {
        use whippy_resolved_rules::bad_bit_mask::Verdict;
        match self {
            Self::Native | Self::Nagz => Verdict::Evaluated,
            Self::Clippy => Verdict::Clippy,
        }
    }

    pub fn casts(self) -> CastModel {
        match self {
            Self::Native | Self::Nagz => CastModel::Values,
            Self::Clippy => CastModel::Clippy,
        }
    }

    pub fn clamp_bound_order(self) -> whippy_resolved_rules::manual_clamp::BoundOrder {
        use whippy_resolved_rules::manual_clamp::BoundOrder;
        match self {
            Self::Native | Self::Nagz => BoundOrder::Strict,
            Self::Clippy => BoundOrder::AllowEqual,
        }
    }

    pub fn underscore_field_markers(self) -> whippy_evidence::MarkerPolicy {
        match self {
            Self::Native | Self::Clippy => whippy_evidence::MarkerPolicy::Resolved,
            Self::Nagz => whippy_evidence::MarkerPolicy::Written,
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
            Self::Clippy | Self::Nagz => !matches!(code.lint_severity(), Some(Severity::Warning)),
        }
    }
}

fn nagz_recognizes(name: &str) -> bool {
    const ELIGIBLE: &[&str] = include!("nagz_default_eligible.rs");
    ELIGIBLE.binary_search(&name).is_ok()
}
