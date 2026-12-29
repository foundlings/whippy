//! Detect empty waits on standard atomic operations with resolved receiver types.
use crate::pattern_sites::ask;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasLoopBody};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Origin, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::missing_spin_loop",
    groups: &["clippy::perf", "clippy::default"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    receiver: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let loop_expr = ast::WhileExpr::cast(node.clone())?;
        let condition = unpack_condition(loop_expr.condition()?)?;
        let call = ast::MethodCallExpr::cast(condition.syntax().clone())?;
        if !matches!(
            call.name_ref()?.text(),
            "load" | "compare_exchange" | "compare_exchange_weak"
        ) {
            return None;
        }
        let receiver = call.receiver()?;
        let body = loop_expr.loop_body()?;
        let list = body.stmt_list()?;
        if list.statements().next().is_some() || list.tail_expr().is_some() {
            return None;
        }
        Some(Self {
            range: body.syntax().text_range(),
            receiver: ask(&receiver, Want::Type),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.receiver
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Some(Type::Adt {
            origin: Origin::Builtin,
            path,
            ..
        }) = facts.type_of(self.receiver.span)
        else {
            return None;
        };
        let name = path.rsplit("::").next()?;
        if path != "sync::atomic::Atomic"
            && !matches!(
                name,
                "AtomicBool"
                    | "AtomicU8"
                    | "AtomicU16"
                    | "AtomicU32"
                    | "AtomicU64"
                    | "AtomicUsize"
                    | "AtomicI8"
                    | "AtomicI16"
                    | "AtomicI32"
                    | "AtomicI64"
                    | "AtomicIsize"
            )
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "busy-waiting loop should at least have a spin loop hint",
        })
    }
}

fn unpack_condition(mut condition: ast::Expr) -> Option<ast::Expr> {
    loop {
        if let ast::Expr::BlockExpr(block) = &condition {
            let list = block.stmt_list()?;
            if list.statements().next().is_some() {
                return Some(condition);
            }
            condition = list.tail_expr()?;
            continue;
        }
        if let ast::Expr::PrefixExpr(prefix) = &condition {
            condition = prefix.expr()?;
            continue;
        }
        if let ast::Expr::BinExpr(binary) = &condition {
            let left = unpack_condition(binary.lhs()?)?;
            if ast::MethodCallExpr::can_cast(left.syntax().kind()) {
                return Some(left);
            }
            condition = binary.rhs()?;
            continue;
        }
        return Some(condition);
    }
}

/// Syntax-only compatibility for this module's unit tests. Production uses `Site` with worker evidence.
#[cfg(test)]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let site = Site::lower(node)?;
    let function = node.ancestors().find_map(ast::Fn::cast)?;
    let text = function.syntax().text().to_string();
    [
        "std::sync::atomic::AtomicBool",
        "core::sync::atomic::AtomicBool",
        "std::sync::atomic::AtomicUsize",
        "core::sync::atomic::AtomicUsize",
    ]
    .iter()
    .any(|atomic| text.contains(atomic))
    .then_some(Candidate {
        lint: &LINT,
        range: site.range,
        message: "busy-waiting loop should at least have a spin loop hint",
    })
}

#[cfg(test)]
#[path = "tests/missing_spin_loop.rs"]
mod tests;
