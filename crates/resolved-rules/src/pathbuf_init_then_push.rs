//! A newly initialized `PathBuf` followed immediately by `push`.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use ra_ap_syntax::ast::{HasName, HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::pathbuf_init_then_push",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    question: Ask,
    replacement: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let first = ast::Stmt::cast(node.clone())?;
        let next = ast::ExprStmt::cast(node.next_sibling()?)?;
        let ast::Expr::MethodCallExpr(push) = next.expr()? else {
            return None;
        };
        if push.name_ref()?.text() != "push" {
            return None;
        }
        if [node, next.syntax()].into_iter().any(|stmt| {
            stmt.descendants().filter_map(ast::Attr::cast).any(|attr| {
                attr.path().is_some_and(|path| {
                    path.syntax().text() == "cfg" || path.syntax().text() == "cfg_attr"
                })
            })
        }) {
            return None;
        }
        let (binding, prefix, initializer) = match first {
            ast::Stmt::LetStmt(declaration) => {
                let ast::Pat::IdentPat(pattern) = declaration.pat()? else {
                    return None;
                };
                if pattern.mut_token().is_none()
                    || pattern.ref_token().is_some()
                    || pattern.pat().is_some()
                {
                    return None;
                }
                let name = pattern.name()?.text().to_string();
                let initializer = declaration.initializer()?;
                let ty = declaration
                    .ty()
                    .map(|ty| format!(": {}", ty.syntax().text()));
                let prefix = format!("let mut {name}{} = ", ty.unwrap_or_default());
                (name, prefix, initializer.syntax().text().to_string())
            },
            ast::Stmt::ExprStmt(statement) => {
                let ast::Expr::BinExpr(assignment) = statement.expr()? else {
                    return None;
                };
                if assignment.op_token()?.kind() != ra_ap_syntax::SyntaxKind::EQ {
                    return None;
                }
                let ast::Expr::PathExpr(path) = assignment.lhs()? else {
                    return None;
                };
                let path = path.path()?;
                if path.qualifier().is_some() {
                    return None;
                }
                let name = path.segment()?.name_ref()?.text().to_string();
                let prefix = format!("{name} = ");
                (name, prefix, assignment.rhs()?.syntax().text().to_string())
            },
            _ => return None,
        };
        let receiver = push.receiver()?;
        if receiver.syntax().text().to_string() != binding {
            return None;
        }
        let arguments = push.arg_list()?;
        if arguments.args().count() != 1 {
            return None;
        }
        let argument = arguments.args().next()?.syntax().text().to_string();
        let replacement = if initializer == "PathBuf::new()"
            && argument.starts_with('"')
            && matches!(arguments.args().next()?, ast::Expr::Literal(_))
        {
            format!("{prefix}PathBuf::from({argument});")
        } else {
            format!("{prefix}{initializer}.join({argument});")
        };
        Some(Self {
            range: TextRange::new(node.text_range().start(), next.syntax().text_range().end()),
            question: crate::ask(push.syntax().text_range(), Want::PathBufPush),
            replacement,
        })
    }

    #[must_use]
    pub const fn range(&self) -> TextRange {
        self.range
    }

    #[must_use]
    pub const fn ask(&self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if !matches!(
            facts.answer(self.question.span, Want::PathBufPush)?,
            Answer::Holds(true)
        ) {
            return None;
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "calls to `push` immediately after creation",
            },
            crate::SourceEdit {
                range: self.range,
                replacement: self.replacement.clone(),
            },
        ))
    }
}

#[cfg(test)]
#[path = "tests/pathbuf_init_then_push.rs"]
mod tests;
