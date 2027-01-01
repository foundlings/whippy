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
    expression: TextRange,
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
                expression: call.syntax().text_range(),
                replacement: format!("{}.to_owned()", receiver.syntax().text()),
            });
        }
        let path = ast::PathExpr::cast(node.clone())?;
        let parent = path.syntax().parent()?.ancestors().find_map(ast::CallExpr::cast)?;
        let args = parent.arg_list()?;
        if !args.args().any(|arg| arg.syntax() == path.syntax()) {
            return None;
        }
        Some(Self {
            range: path.syntax().text_range(),
            expression: path.syntax().text_range(),
            replacement: "str::to_owned".to_owned(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.expression, Want::StrToString)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if !matches!(facts.answer(self.question().span, Want::StrToString)?, whippy_evidence::Answer::Holds(true)) {
            return None;
        }
        Some((
            Candidate { range: self.range, lint: &LINT, message: "`to_string()` called on a `&str`" },
            crate::SourceEdit { range: self.range, replacement: self.replacement.clone() },
        ))
    }
}
