use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::create_dir",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub const MESSAGE: &str = "calling `std::fs::create_dir` where there may be a better way";

pub struct Site {
    pub range: TextRange,
    name: TextRange,
    path: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        if call.arg_list()?.args().count() != 1 {
            return None;
        }
        let ast::Expr::PathExpr(path_expr) = call.expr()? else {
            return None;
        };
        let path = path_expr.path()?;
        let name = path.segment()?.name_ref()?;
        if name.text() != "create_dir" {
            return None;
        }
        Some(Self {
            range: call.syntax().text_range(),
            name: name.syntax().text_range(),
            path: path.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> whippy_evidence::Ask {
        crate::ask(self.range, Want::CreateDir)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.question().span, Want::CreateDir),
            Some(Answer::Holds(true))
        )
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: MESSAGE,
        })
    }

    #[must_use]
    pub fn changes(&self) -> Vec<crate::SourceEdit> {
        let full = self.path != self.name;
        let mut changes = vec![crate::SourceEdit {
            range: TextRange::empty(self.name.end()),
            replacement: "_all".to_owned(),
        }];
        if !full {
            changes.push(crate::SourceEdit {
                range: TextRange::empty(self.path.start()),
                replacement: "std::fs::".to_owned(),
            });
        }
        changes
    }
}
