use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::with_capacity_zero",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    path: String,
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
        let path_text = path.syntax().text().to_string();
        if path_text.rsplit_once("::")?.1 != "with_capacity" {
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
        let comment_free = !call.syntax().descendants_with_tokens().any(|element| {
            element.kind() == SyntaxKind::COMMENT
        });
        Some(Self {
            range,
            path: path_text,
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
            want: Want::Type,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        let ask = self.question();
        let type_answer = facts.answer(ask.span, ask.want);
        if !crate::container_type::is_builtin(
            type_answer,
            &[
                "vec::Vec",
                "string::String",
                "collections::hash::map::HashMap",
                "collections::hash::set::HashSet",
                "collections::vec_deque::VecDeque",
                "collections::binary_heap::BinaryHeap",
                "path::PathBuf",
                "ffi::os_str::OsString",
            ],
        ) {
            return None;
        }
        let (type_path, _) = self.path.rsplit_once("::")?;
        let replacement = format!("{type_path}::new()");
        let edit = self.comment_free.then_some(crate::SourceEdit {
            range: self.range,
            replacement,
        });
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "calling `with_capacity(0)` is equivalent to `new()`",
            },
            edit?,
        ))
    }
}

#[cfg(test)]
#[path = "tests/with_capacity_zero.rs"]
mod tests;
