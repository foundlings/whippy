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
    callback: Callback,
}
enum Callback {
    Function(crate::SourceEdit),
    Closure(Option<crate::SourceEdit>),
}
fn reduce(expr: ast::Expr) -> Option<String> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Other closure bodies cannot yield the expected unit expression"
    )]
    match expr {
        ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_) => Some(expr.to_string()),
        ast::Expr::BlockExpr(block) if block.modifier().is_none() => {
            let list = block.stmt_list()?;
            let mut statements = list.statements();
            match (statements.next(), statements.next(), list.tail_expr()) {
                (None, None, Some(inner)) => reduce(inner),
                (Some(ast::Stmt::ExprStmt(stmt)), None, None)
                    if stmt.semicolon_token().is_some() =>
                {
                    Some(stmt.to_string())
                },
                _ => None,
            }
        },
        _ => None,
    }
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
        let receiver = call.receiver()?;
        let mut args = call.arg_list()?.args();
        let callback = args.next()?;
        if args.next().is_some() {
            return None;
        }
        let edit = |name: String, body: String| crate::SourceEdit {
            range: statement.syntax().text_range(),
            replacement: format!("if let Some({name}) = {receiver} {{ {body} }}"),
        };
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Unsupported callback shapes have no safe rewrite"
        )]
        let callback = match callback {
            ast::Expr::ClosureExpr(closure) => {
                let pat = closure.param_list()?.params().next()?.pat()?;
                Callback::Closure(reduce(closure.body()?).map(|body| edit(pat.to_string(), body)))
            },
            ast::Expr::PathExpr(path) => {
                #[expect(
                    clippy::wildcard_enum_match_arm,
                    reason = "Only paths and fields supply a name for the binding"
                )]
                let name = match &receiver {
                    ast::Expr::FieldExpr(_) => receiver.to_string().replace('.', "_"),
                    ast::Expr::PathExpr(_) => format!("_{receiver}"),
                    _ => "a".to_owned(),
                };
                let body = format!("{path}({name})");
                Callback::Function(edit(name, body))
            },
            _ => return None,
        };
        Some(Self {
            range: node.text_range(),
            receiver: receiver.syntax().text_range(),
            callback,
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
    fn output<'a>(&self, facts: &'a Facts) -> Option<&'a Answer> {
        let [receiver, output] = self.asks();
        let standard_option = matches!(facts.answer(receiver.span, receiver.want), Some(Answer::Type(Type::Adt { origin: whippy_evidence::Origin::Builtin, path, .. })) if path.ends_with("::Option"));
        if !standard_option {
            return None;
        }
        facts.answer(output.span, output.want)
    }
    #[must_use]
    pub fn change(&self, facts: &Facts) -> Option<(Candidate, &crate::SourceEdit)> {
        let (message, edit) = match (&self.callback, self.output(facts)?) {
            (Callback::Function(edit), Answer::Holds(true)) => (
                "called `map(f)` on an `Option` value where `f` is a function that returns the unit type `()`",
                edit,
            ),
            (Callback::Closure(Some(edit)), Answer::Type(Type::Never)) => (
                "called `map(f)` on an `Option` value where `f` is a closure that returns the unit type `()`",
                edit,
            ),
            _ => return None,
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message,
            },
            edit,
        ))
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (matches!(self.callback, Callback::Closure(_))
            && self.output(facts) == Some(&Answer::Holds(true)))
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
