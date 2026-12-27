use crate::{ask, code_range};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasAttrs},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::useless_conversion",
    groups: &["clippy::complexity", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Conversion {
    pub range: TextRange,
    expression: TextRange,
}

impl Conversion {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            if call.name_ref()?.text() != "into" || call.arg_list()?.args().next().is_some() {
                return None;
            }
        } else {
            let call = ast::CallExpr::cast(node.clone())?;
            let ast::Expr::PathExpr(callee) = call.expr()? else {
                return None;
            };
            if callee.path()?.segment()?.name_ref()?.text() != "from"
                || call.arg_list()?.args().count() != 1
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
        }
        Some(Self {
            range: code_range(node),
            expression: node.text_range(),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        ask(self.expression, Want::IdentityConversion)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        facts
            .holds(question.span, question.want)
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "useless conversion to the same type",
            })
    }
}
