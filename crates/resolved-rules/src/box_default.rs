use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::box_default",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    call: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        let ast::Expr::PathExpr(callee) = call.expr()? else {
            return None;
        };
        if callee.path()?.segment()?.name_ref()?.text() != "new" {
            return None;
        }
        let list = call.arg_list()?;
        let mut arguments = list.args();
        let first = arguments.next()?;
        let possible = if let ast::Expr::CallExpr(argument) = first {
            let ast::Expr::PathExpr(constructor) = argument.expr()? else {
                return None;
            };
            let name = constructor.path()?.segment()?.name_ref()?;
            matches!(name.text(), "new" | "default" | "from")
        } else if let ast::Expr::MacroExpr(invocation) = first {
            let call = invocation.macro_call()?;
            call.path()?.segment()?.name_ref()?.text() == "vec"
        } else {
            return None;
        };
        if !possible || arguments.next().is_some() {
            return None;
        }
        let outer = node
            .ancestors()
            .skip(1)
            .take_while(|parent| ast::ParenExpr::can_cast(parent.kind()))
            .last();
        let range = outer.as_ref().unwrap_or(node).text_range();
        Some(Self {
            range,
            call: node.text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.call, Want::BoxDefault)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        facts
            .holds(question.span, question.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "`Box::new(_)` of default value",
            })
    }
}

#[cfg(test)]
#[path = "tests/box_default.rs"]
mod tests;
