use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Origin, Span, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::result_map_unit_fn",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};
pub struct Site {
    pub range: TextRange,
    receiver: TextRange,
    callback: Callback,
}

enum Callback {
    Function,
    Closure,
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
        let mut args = call.arg_list()?.args();
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only written closures and function paths can provide callback evidence."
        )]
        let callback = match args.next()? {
            ast::Expr::ClosureExpr(_) => Callback::Closure,
            ast::Expr::PathExpr(_) => Callback::Function,
            _ => return None,
        };
        if args.next().is_some() {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            callback,
            receiver: call.receiver()?.syntax().text_range(),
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
                    start: self.range.start().into(),
                    end: self.range.end().into(),
                },
                want: Want::UnitMapCallback,
            },
        ]
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let [receiver, callback] = self.asks();
        let standard_result = matches!(facts.answer(receiver.span, receiver.want), Some(Answer::Type(Type::Adt { origin: Origin::Builtin, path, .. })) if path.ends_with("::Result"));
        let unit_callback = matches!(
            facts.answer(callback.span, callback.want),
            Some(Answer::Holds(true) | Answer::Type(Type::Never))
        );
        (standard_result && unit_callback).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: match self.callback {
                Callback::Function => "called `map(f)` on a `Result` value where `f` is a function that returns the unit type `()`",
                Callback::Closure => "called `map(f)` on a `Result` value where `f` is a closure that returns the unit type `()`",
            },
        })
    }
}
#[cfg(test)]
#[path = "tests/result_map_unit_fn.rs"]
mod tests;
