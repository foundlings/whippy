//! Match written constructor patterns to the receiver type of their impl.
use crate::{
    ask,
    written_msrv::{self, Msrv},
};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::use_self",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Pattern {
    pub range: TextRange,
    written: Msrv,
}

fn inside_impl(node: &SyntaxNode) -> bool {
    for owner in node.ancestors().skip(1) {
        if ast::Impl::can_cast(owner.kind()) {
            return true;
        }
        if ast::Item::can_cast(owner.kind())
            && !owner
                .parent()
                .is_some_and(|parent| ast::AssocItemList::can_cast(parent.kind()))
        {
            return false;
        }
    }
    false
}

impl Pattern {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        match ast::Pat::cast(node.clone())? {
            ast::Pat::PathPat(path) => {
                path.path()?;
            },
            ast::Pat::TupleStructPat(tuple) => {
                tuple.path()?;
            },
            ast::Pat::RecordPat(record) => {
                record.path()?;
            },
            ast::Pat::IdentPat(ident) if ident.name()?.text().chars().next()?.is_uppercase() => {},
            _ => return None,
        }
        inside_impl(node).then_some(Self {
            range: node.text_range(),
            written: written_msrv::inherited(node)?,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        ask(self.range, Want::UseSelfPattern)
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &Facts,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<Candidate> {
        let version = match self.written {
            Msrv::Explicit(major, minor) => Some((u64::from(major), u64::from(minor))),
            Msrv::Unspecified => match configured {
                Some(value) => {
                    let (major, minor) = written_msrv::parse(value)?;
                    Some((u64::from(major), u64::from(minor)))
                },
                None => manifest,
            },
        };
        if version.is_some_and(|version| version < (1, 37)) {
            return None;
        }
        let question = self.question();
        let Some(Answer::Spans(spans)) = facts.answer(question.span, question.want) else {
            return None;
        };
        let [span] = spans.as_slice() else {
            return None;
        };
        let range = TextRange::new(span.start.into(), span.end.into());
        self.range.contains_range(range).then_some(Candidate {
            lint: &LINT,
            range,
            message: "unnecessary structure name repetition",
        })
    }
}
