use crate::{Reference, written_msrv::Msrv};
use ra_ap_syntax::TextRange;
use whippy_candidate::Candidate;
use whippy_evidence::{Definition, Facts, Origin, Owner};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::incompatible_msrv",
    groups: &["clippy::suspicious", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

const IS_NONE_OR: (u32, u32) = (1, 82);

#[must_use]
pub fn check(reference: &Reference, facts: &Facts, configured: Option<&str>) -> Option<Candidate> {
    if reference.kind != crate::Kind::Method || reference.name != "is_none_or" {
        return None;
    }
    if !matches!(
        facts.definition(reference.ask().span),
        Some(Definition::Method {
            owner: Owner::Inherent {
                origin: Origin::Builtin,
                path,
            },
            name,
        }) if path == "option::Option" && name == "is_none_or"
    ) {
        return None;
    }
    let supported = match reference.local_msrv? {
        Msrv::Explicit(major, minor) => (major, minor) >= IS_NONE_OR,
        Msrv::Unspecified => crate::written_msrv::parse(configured?)? >= IS_NONE_OR,
    };
    if supported {
        return None;
    }
    let end = reference
        .range
        .start()
        .checked_add(ra_ap_syntax::TextSize::of("is_none_or"))?;
    Some(Candidate {
        lint: &LINT,
        range: TextRange::new(reference.range.start(), end),
        message: "this item is stable since Rust 1.82, but the configured MSRV is older",
    })
}

#[cfg(test)]
#[path = "tests/incompatible_msrv.rs"]
mod tests;

/// A written use with a local MSRV. Avoid querying every path in unconfigured files.
pub struct Site {
    pub range: TextRange,
    ask: whippy_evidence::Ask,
    current: (u32, u32, u32),
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        use ra_ap_syntax::{AstNode, ast};
        let range = if ast::MacroCall::can_cast(node.kind()) {
            node.text_range()
        } else if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            let name = call.name_ref()?;
            // The configured Option check already owns this method.
            if name.text() == "is_none_or" {
                return None;
            }
            TextRange::new(name.syntax().text_range().start(), node.text_range().end())
        } else {
            let path = ast::Path::cast(node.clone())?;
            let parent = node.parent()?;
            if !ast::PathExpr::can_cast(parent.kind()) && !ast::PathType::can_cast(parent.kind()) {
                return None;
            }
            path.syntax().text_range()
        };
        let crate::written_msrv::Written::Version(major, minor, patch) =
            crate::written_msrv::lookup(node)?
        else {
            return None;
        };
        Some(Self {
            range,
            ask: crate::ask(node.text_range(), whippy_evidence::Want::Stability),
            current: (major, minor, patch),
        })
    }

    #[must_use]
    pub const fn ask(&self) -> whippy_evidence::Ask {
        self.ask
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, String)> {
        let whippy_evidence::Answer::StableSince(Some(version)) =
            facts.answer(self.ask.span, self.ask.want)?
        else {
            return None;
        };
        self.finding(self.range, version)
    }

    pub fn expanded<'a>(
        &'a self,
        facts: &'a Facts,
    ) -> impl Iterator<Item = (Candidate, String)> + 'a {
        let sites = match facts.answer(self.ask.span, self.ask.want) {
            Some(whippy_evidence::Answer::MacroStability(sites)) => sites.as_slice(),
            _ => &[],
        };
        sites.iter().filter_map(|(span, version)| {
            if span.start >= span.end {
                return None;
            }
            self.finding(TextRange::new(span.start.into(), span.end.into()), version)
        })
    }

    fn finding(
        &self,
        range: TextRange,
        version: &whippy_evidence::StableSince,
    ) -> Option<(Candidate, String)> {
        let (major, minor, patch) = self.current;
        if self.current >= (version.major, version.minor, version.patch) {
            return None;
        }
        let context = if version.const_call {
            " in a `const` context"
        } else {
            ""
        };
        let message = format!(
            "current MSRV (Minimum Supported Rust Version) is `{major}.{minor}.{patch}` but this item is stable{context} since `{}.{}.{}`",
            version.major, version.minor, version.patch
        );
        Some((
            Candidate {
                lint: &LINT,
                range,
                message: "this item requires a newer Rust version",
            },
            message,
        ))
    }
}
