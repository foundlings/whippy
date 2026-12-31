use crate::{ask, code_range};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasAttrs},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::useless_conversion",
    groups: &["clippy::complexity", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

#[derive(Clone, Copy)]
enum Form {
    Value,
    Iterator,
}

#[derive(Clone, Copy)]
pub struct Conversion {
    pub range: TextRange,
    expression: TextRange,
    form: Form,
}

#[cfg(test)]
#[path = "tests/useless_conversion.rs"]
mod tests;

impl Conversion {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let (form, range) = if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            let mut arguments = call.arg_list()?.args();
            match call.name_ref()?.text() {
                "into" | "try_into" if arguments.next().is_none() => {
                    (Form::Value, code_range(node))
                },
                "into_iter" if arguments.next().is_none() => (Form::Iterator, code_range(node)),
                "map" | "map_err" | "map_break" | "map_continue" => {
                    let mut argument = arguments.next()?;
                    while let ast::Expr::ParenExpr(group) = argument {
                        argument = group.expr()?;
                    }
                    let ast::Expr::PathExpr(function) = argument else {
                        return None;
                    };
                    let name = function.path()?.segment()?.name_ref()?;
                    if !matches!(name.text(), "from" | "into") || arguments.next().is_some() {
                        return None;
                    }
                    let start = call.dot_token()?.text_range().start();
                    (Form::Value, TextRange::new(start, node.text_range().end()))
                },
                _ => return None,
            }
        } else {
            let call = ast::CallExpr::cast(node.clone())?;
            let ast::Expr::PathExpr(callee) = call.expr()? else {
                return None;
            };
            if !matches!(
                callee.path()?.segment()?.name_ref()?.text(),
                "from" | "try_from"
            ) || call.arg_list()?.args().count() != 1
                || node
                    .ancestors()
                    .filter_map(ast::AnyHasAttrs::cast)
                    .any(|item| {
                        item.attrs().any(|attr| {
                            attr.simple_name().as_deref() == Some("automatically_derived")
                        })
                    })
            {
                return None;
            }
            (Form::Value, code_range(node))
        };
        Some(Self {
            range,
            expression: node.text_range(),
            form,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        let want = match self.form {
            Form::Value => Want::IdentityConversion,
            Form::Iterator => Want::IteratorIdentity,
        };
        ask(self.expression, want)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        let message = if facts.holds(question.span, question.want) {
            "useless conversion to the same type"
        } else if matches!(
            facts.answer(question.span, question.want),
            Some(Answer::IteratorArgument)
        ) {
            "explicit iterator conversion in an argument accepting IntoIterator"
        } else {
            return None;
        };
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message,
        })
    }
}
