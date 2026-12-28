use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::option_map_unit_fn",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};
pub struct Site {
    pub range: TextRange,
    receiver: TextRange,
    output: TextRange,
}
impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "map" {
            return None;
        }
        let statement = ast::ExprStmt::cast(node.parent()?)?;
        statement.semicolon_token()?;
        let callback = call.arg_list()?.args().next()?;
        let ast::Expr::ClosureExpr(closure) = callback else {
            return None;
        };
        let body = closure.body()?;
        Some(Self {
            range: node.text_range(),
            receiver: call.receiver()?.syntax().text_range(),
            output: body.syntax().text_range(),
        })
    }
    #[must_use]
    pub fn asks(&self) -> [Ask; 2] {
        [
            Ask {
                span: Span {
                    start: self.receiver.start().into(),
                    end: self.receiver.end().into(),
                },
                want: Want::Type,
            },
            Ask {
                span: Span {
                    start: self.output.start().into(),
                    end: self.output.end().into(),
                },
                want: Want::Unit,
            },
        ]
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let [receiver, output] = self.asks();
        let standard_option = matches!(facts.answer(receiver.span, receiver.want), Some(Answer::Type(Type::Adt { origin: whippy_evidence::Origin::Builtin, path, .. })) if path.ends_with("::Option"));
        (standard_option && facts.answer(output.span, output.want) == Some(&Answer::Holds(true)))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "`Option::map` callback returns unit",
            })
    }
}
#[cfg(test)]
#[path = "tests/option_map_unit_fn.rs"]
mod tests;
