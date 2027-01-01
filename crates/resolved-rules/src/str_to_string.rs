use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::str_to_string",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    message: &'static str,
    replacement: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            let name = call.name_ref()?;
            if name.text() != "to_string" || call.arg_list()?.args().next().is_some() {
                return None;
            }
            let receiver = call.receiver()?;
            return Some(Self {
                range: call.syntax().text_range(),
                message: "`to_string()` called on a `&str`",
                replacement: format!("{}.to_owned()", receiver.syntax().text()),
            });
        }
        let path = ast::PathExpr::cast(node.clone())?;
        if path.path()?.segment()?.name_ref()?.text() != "to_string" {
            return None;
        }
        let list = ast::ArgList::cast(node.parent()?)?;
        if !matches!(
            ast::Expr::cast(list.syntax().parent()?)?,
            ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_)
        ) {
            return None;
        }
        Some(Self {
            range: path.syntax().text_range(),
            message: "`ToString::to_string` used as `&str` to `String` converter",
            replacement: "str::to_owned".to_owned(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.range, Want::StrToString)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if !matches!(
            facts.answer(self.question().span, Want::StrToString)?,
            whippy_evidence::Answer::Holds(true)
        ) {
            return None;
        }
        Some((
            Candidate {
                range: self.range,
                lint: &LINT,
                message: self.message,
            },
            crate::SourceEdit {
                range: self.range,
                replacement: self.replacement.clone(),
            },
        ))
    }
}
