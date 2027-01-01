use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, UndefinedLayout, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::transmute_undefined_repr",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: ra_ap_syntax::TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        let ast::Expr::PathExpr(path) = call.expr()? else {
            return None;
        };
        let name = path.path()?.segment()?.name_ref()?;
        (name.text() == "transmute").then_some(Self {
            range: call.syntax().text_range(),
        })
    }

    #[must_use]
    pub const fn ask(&self) -> Ask {
        crate::ask(self.range, Want::TransmuteLayout)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, String)> {
        let ask = self.ask();
        let Answer::UndefinedLayout(Some(layout)) = facts.answer(ask.span, ask.want)? else {
            return None;
        };
        let message = match layout {
            UndefinedLayout::From(from) => {
                format!("transmute from `{from}` which has an undefined layout")
            },
            UndefinedLayout::Into(to) => {
                format!("transmute into `{to}` which has an undefined layout")
            },
            UndefinedLayout::Both { from, to } => format!(
                "transmute from `{from}` to `{to}`, both of which have an undefined layout"
            ),
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "transmute involves a type with undefined layout",
            },
            message,
        ))
    }
}

#[cfg(test)]
#[path = "tests/transmute_undefined_repr.rs"]
mod tests;
