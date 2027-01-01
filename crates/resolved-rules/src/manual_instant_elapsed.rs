use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_instant_elapsed",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    replacement: String,
}
impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let (left, right) = if let Some(binary) = ast::BinExpr::cast(node.clone()) {
            if binary.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::Sub) {
                return None;
            }
            (binary.lhs()?, binary.rhs()?)
        } else {
            let call = ast::MethodCallExpr::cast(node.clone())?;
            if call.name_ref()?.text() != "sub" {
                return None;
            }
            let mut args = call.arg_list()?.args();
            let arg = args.next()?;
            if args.next().is_some() {
                return None;
            }
            (call.receiver()?, arg)
        };
        let ast::Expr::CallExpr(now) = left else {
            return None;
        };
        if now.arg_list()?.args().next().is_some() {
            return None;
        }
        let text = right.syntax().text();
        let replacement = match right {
            ast::Expr::PrefixExpr(_) | ast::Expr::BinExpr(_) | ast::Expr::CastExpr(_) => {
                format!("({text}).elapsed()")
            },
            _ => format!("{text}.elapsed()"),
        };
        Some(Self {
            range: node.text_range(),
            replacement,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.range, Want::InstantElapsed)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if !facts.holds(self.question().span, Want::InstantElapsed) {
            return None;
        }
        let edit = crate::SourceEdit {
            range: self.range,
            replacement: self.replacement.clone(),
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "manual implementation of `Instant::elapsed`",
            },
            edit,
        ))
    }
}
