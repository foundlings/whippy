use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Definition, Owner, Origin, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::with_capacity_zero",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    edit_range: TextRange,
    comment_free: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        let path = match call.expr()? {
            ast::Expr::PathExpr(path) => path.path()?,
            _ => return None,
        };
        let name = path.segment()?.name_ref()?;
        if name.text() != "with_capacity" || path.qualifier().is_none() {
            return None;
        }

        let mut arguments = call.arg_list()?.args();
        let argument = arguments.next()?;
        if arguments.next().is_some() {
            return None;
        }
        let ast::Expr::Literal(literal) = argument else {
            return None;
        };
        let ast::LiteralKind::IntNumber(number) = literal.kind() else {
            return None;
        };
        if !matches!(number.value(), Ok(0)) {
            return None;
        }
        let range = call.syntax().text_range();
        let comment_free = !call
            .syntax()
            .descendants_with_tokens()
            .any(|element| element.kind() == SyntaxKind::COMMENT);
        Some(Self {
            range,
            edit_range: TextRange::new(name.syntax().text_range().start(), range.end()),
            comment_free,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: Span {
                start: self.range.start().into(),
                end: self.range.end().into(),
            },
            want: Want::Definition,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        let ask = self.question();
        let Definition::Method {
            owner:
                Owner::Inherent {
                    origin: Origin::Builtin,
                    path,
                },
            name,
        } = facts.definition(ask.span)?
        else {
            return None;
        };
        if name != "with_capacity"
            || ![
                "vec::Vec",
                "string::String",
                "collections::hash::map::HashMap",
                "collections::hash::set::HashSet",
                "collections::vec_deque::VecDeque",
                "collections::binary_heap::BinaryHeap",
                "path::PathBuf",
                "ffi::os_str::OsString",
            ]
            .contains(&path.as_str())
        {
            return None;
        }
        if !self.comment_free {
            return None;
        }
        let edit = crate::SourceEdit {
            range: self.edit_range,
            replacement: "new()".to_owned(),
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "calling `with_capacity(0)` is equivalent to `new()`",
            },
            edit,
        ))
    }
}

#[cfg(test)]
#[path = "tests/with_capacity_zero.rs"]
mod tests;
