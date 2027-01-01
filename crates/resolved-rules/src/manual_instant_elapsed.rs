use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_instant_elapsed",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    left: TextRange,
    right: TextRange,
    right_text: String,
    parenthesize: bool,
    method: Option<TextRange>,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let (left, right, method) = if let Some(binary) = ast::BinExpr::cast(node.clone()) {
            if binary.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::Sub) {
                return None;
            }
            (binary.lhs()?.syntax().text_range(), binary.rhs()?.syntax().text_range(), None)
        } else if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            if call.name_ref()?.text() != "sub" {
                return None;
            }
            let mut arguments = call.arg_list()?.args();
            let right = arguments.next()?.syntax().text_range();
            if arguments.next().is_some() {
                return None;
            }
            (call.receiver()?.syntax().text_range(), right, Some(node.text_range()))
        } else {
            return None;
        };
        let right_expr = if let Some(binary) = ast::BinExpr::cast(node.clone()) {
            binary.rhs()?
        } else {
            ast::MethodCallExpr::cast(node.clone())?.arg_list()?.args().next()?
        };
        let right_text = right_expr.syntax().text().to_string();
        let parenthesize = matches!(right_expr, ast::Expr::PrefixExpr(_) | ast::Expr::MacroExpr(_));
        Some(Self { range: node.text_range(), left, right, right_text, parenthesize, method })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        ask(self.range, Want::InstantElapsed)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if !facts.holds(self.question().span, Want::InstantElapsed) {
            return None;
        }
        if let Some(method) = self.method
            && !facts.holds(span(method), Want::StandardSubMethod)
        {
            return None;
        }
        let left = facts.type_of(span(self.left))?;
        let right = facts.type_of(span(self.right))?;
        if !instant(left) || !instant(right) {
            return None;
        }
        let edit = crate::SourceEdit {
            range: self.range,
            replacement: if self.parenthesize {
                format!("({}).elapsed()", self.right_text)
            } else {
                format!("{}.elapsed()", self.right_text)
            },
        };
        Some((Candidate { lint: &LINT, range: self.range, message: "manual implementation of `Instant::elapsed`" }, edit))
    }
}

fn instant(ty: &whippy_evidence::Type) -> bool {
    matches!(ty, whippy_evidence::Type::Adt { origin: whippy_evidence::Origin::Builtin, path, .. } if path == "time::Instant")
}

fn span(range: TextRange) -> Span {
    Span { start: range.start().into(), end: range.end().into() }
}

fn ask(range: TextRange, want: Want) -> Ask {
    Ask { span: span(range), want }
}
