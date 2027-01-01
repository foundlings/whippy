use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::volatile_composites",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

const MESSAGE: &str = "volatile operation uses a non-volatile-compatible record";

#[derive(Clone, Copy)]
pub struct Site {
    pub range: TextRange,
    question: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let range = if let Some(call) = ast::CallExpr::cast(node.clone()) {
            let path = ast::PathExpr::cast(call.expr()?.syntax().clone())?;
            let function = path.path()?;
            let name = function.segment()?.name_ref()?;
            if !matches!(name.text(), "read_volatile" | "write_volatile")
                || !standard_volatile_function(function.syntax())
            {
                return None;
            }
            let expected_args = usize::from(name.text() == "write_volatile") + 1;
            let mut args = call.arg_list()?.args();
            for _ in 0..expected_args {
                args.next()?;
            }
            if args.next().is_some() {
                return None;
            }
            call.syntax().text_range()
        } else if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            let name_ref = call.name_ref()?;
            let name = name_ref.text();
            if !matches!(name, "read_volatile" | "write_volatile") {
                return None;
            }
            let expected_args = usize::from(name == "write_volatile");
            let mut args = call.arg_list()?.args();
            for _ in 0..expected_args {
                args.next()?;
            }
            if args.next().is_some() {
                return None;
            }
            call.syntax().text_range()
        } else {
            return None;
        };
        if node
            .descendants()
            .any(|child| ast::MacroCall::can_cast(child.kind()))
        {
            return None;
        }
        Some(Self {
            range,
            question: crate::ask(range, Want::VolatileRecord),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, String)> {
        let Some(Answer::VolatileRecord(type_name)) =
            facts.answer(self.question.span, self.question.want)
        else {
            return None;
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: MESSAGE,
            },
            format!("type `{type_name}` is not volatile-compatible"),
        ))
    }
}

fn standard_volatile_function(path: &SyntaxNode) -> bool {
    let text = path.text().to_string();
    matches!(
        text.as_str(),
        "std::ptr::read_volatile"
            | "std::ptr::write_volatile"
            | "core::ptr::read_volatile"
            | "core::ptr::write_volatile"
            | "::std::ptr::read_volatile"
            | "::std::ptr::write_volatile"
            | "::core::ptr::read_volatile"
            | "::core::ptr::write_volatile"
    )
}

#[cfg(test)]
#[path = "tests/volatile_composites.rs"]
mod tests;
