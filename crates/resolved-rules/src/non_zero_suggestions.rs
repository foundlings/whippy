use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::non_zero_suggestions",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    receiver: String,
    from_name: String,
    divisor: bool,
}

pub struct Finding {
    pub candidate: Candidate,
    pub message: String,
    pub replacement: String,
    pub machine_applicable: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        let ast::Expr::PathExpr(function) = call.expr()? else {
            return None;
        };
        let from_name = function.path()?.segment()?.name_ref()?.text().to_string();
        if from_name != "from" {
            return None;
        }
        let mut args = call.arg_list()?.args();
        let ast::Expr::MethodCallExpr(get) = args.next()? else {
            return None;
        };
        if args.next().is_some()
            || get.name_ref()?.text() != "get"
            || get.arg_list()?.args().next().is_some()
            || call
                .syntax()
                .descendants()
                .any(|child| ast::MacroCall::can_cast(child.kind()))
        {
            return None;
        }
        let receiver = get.receiver()?.syntax().text().to_string();
        let mut binary = false;
        let mut divisor = false;
        for ancestor in call.syntax().ancestors().skip(1) {
            if let Some(parent) = ast::BinExpr::cast(ancestor.clone()) {
                binary = true;
                divisor = parent
                    .rhs()
                    .is_some_and(|rhs| rhs.syntax() == call.syntax())
                    && matches!(
                        parent.op_kind(),
                        Some(ast::BinaryOp::ArithOp(
                            ast::ArithOp::Div | ast::ArithOp::Rem
                        ))
                    );
                break;
            }
        }
        if binary && !divisor {
            return None;
        }
        Some(Self {
            range: call.syntax().text_range(),
            receiver,
            from_name,
            divisor,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.range, Want::NonZeroConversion)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Finding> {
        let Answer::Type(Type::Integer(target)) =
            facts.answer(crate::span(self.range), Want::NonZeroConversion)?
        else {
            return None;
        };
        if self.divisor && !target.starts_with('u') {
            return None;
        }
        let mut chars = target.chars();
        let prefix = chars.next()?.to_ascii_uppercase();
        let target_non_zero = format!("NonZero{prefix}{}", chars.as_str());
        let replacement = format!("{target_non_zero}::{}({})", self.from_name, self.receiver);
        let message = format!(
            "consider using `{target_non_zero}::{}()` for more efficient and type-safe conversion",
            self.from_name
        );
        Some(Finding {
            candidate: Candidate {
                lint: &LINT,
                range: self.range,
                message: "consider preserving the NonZero type through conversion",
            },
            message,
            replacement,
            machine_applicable: self.divisor,
        })
    }
}
