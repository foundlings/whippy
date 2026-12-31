//! Check control transfers and typed diverging calls in a written loop body.
use crate::{answer::node, extraction::Sema};
use ra_ap_hir::MacroKind;
use ra_ap_syntax::{AstNode, SourceFile, SyntaxNode, ast, ast::HasLoopBody};
use whippy_evidence::{Answer, Reason, Span};

struct LoopStack {
    labels: Vec<Option<String>>,
    remaining_expansions: u8,
}

fn name(lifetime: &ast::Lifetime) -> String {
    lifetime.syntax().text().to_string()
}

fn loop_label(node: &SyntaxNode) -> Option<Option<String>> {
    let label = if let Some(loop_) = ast::LoopExpr::cast(node.clone()) {
        loop_.label()
    } else if let Some(loop_) = ast::ForExpr::cast(node.clone()) {
        loop_.label()
    } else {
        ast::WhileExpr::cast(node.clone())?.label()
    };
    Some(label.and_then(|label| label.lifetime()).as_ref().map(name))
}

fn separate_body(node: &SyntaxNode) -> bool {
    ast::ClosureExpr::can_cast(node.kind())
        || ast::Item::can_cast(node.kind())
        || ast::BlockExpr::cast(node.clone()).is_some_and(|block| {
            matches!(
                block.modifier(),
                Some(
                    ast::BlockModifier::Async(_)
                        | ast::BlockModifier::AsyncGen(_)
                        | ast::BlockModifier::Gen(_)
                        | ast::BlockModifier::Const(_)
                )
            )
        })
}

fn supported_expansion(sema: &Sema<'_>, call: &ast::MacroCall) -> Option<SyntaxNode> {
    let item = sema.resolve_macro_call(call)?;
    let defining_crate = item.module(sema.db).krate(sema.db);
    let local = defining_crate == sema.scope(call.syntax())?.krate();
    let standard = defining_crate.is_builtin(sema.db)
        && matches!(
            item.name(sema.db).as_str(),
            "matches" | "print" | "println" | "format_args" | "format_args_nl"
        );
    let supported = match item.kind(sema.db) {
        MacroKind::Declarative => local || standard,
        MacroKind::DeclarativeBuiltIn => standard,
        MacroKind::Derive
        | MacroKind::DeriveBuiltIn
        | MacroKind::Attr
        | MacroKind::AttrBuiltIn
        | MacroKind::ProcMacro => false,
    };
    supported
        .then(|| sema.expand_macro_call(call))
        .flatten()
        .map(|expansion| expansion.value)
}

impl LoopStack {
    fn macro_stays(&mut self, sema: &Sema<'_>, call: &ast::MacroCall, remaining: u16) -> bool {
        let Some(budget) = self.remaining_expansions.checked_sub(1) else {
            return false;
        };
        self.remaining_expansions = budget;
        supported_expansion(sema, call)
            .is_some_and(|root| self.stays_in_loop(sema, &root, remaining))
    }

    fn stays_in_loop(&mut self, sema: &Sema<'_>, node: &SyntaxNode, remaining: u16) -> bool {
        let Some(remaining) = remaining.checked_sub(1) else {
            return false;
        };
        if let Some(call) = ast::MacroCall::cast(node.clone()) {
            return self.macro_stays(sema, &call, remaining);
        }
        if separate_body(node) {
            return true;
        }
        let kind = node.kind();
        if ast::ReturnExpr::can_cast(kind)
            || ast::YieldExpr::can_cast(kind)
            || ast::TryExpr::can_cast(kind)
        {
            return false;
        }
        if let Some(exit) = ast::BreakExpr::cast(node.clone()) {
            if self.labels.len() == 1 {
                return false;
            }
            if let Some(label) = exit.lifetime().as_ref().map(name)
                && self.labels.first().and_then(Option::as_ref) == Some(&label)
            {
                return false;
            }
        }
        if let Some(next) = ast::ContinueExpr::cast(node.clone())
            && let Some(label) = next.lifetime().as_ref().map(name)
            && !self
                .labels
                .iter()
                .any(|active| active.as_ref() == Some(&label))
        {
            return false;
        }
        if (ast::CallExpr::can_cast(kind) || ast::MethodCallExpr::can_cast(kind))
            && let Some(expr) = ast::Expr::cast(node.clone())
        {
            let Some(ty) = sema.type_of_expr(&expr) else {
                return false;
            };
            if ty.original.is_never() || ty.original.is_unknown() {
                return false;
            }
        }
        if let Some(label) = loop_label(node) {
            self.labels.push(label);
            let stays = node
                .children()
                .all(|child| self.stays_in_loop(sema, &child, remaining));
            self.labels.pop();
            stays
        } else {
            node.children()
                .all(|child| self.stays_in_loop(sema, &child, remaining))
        }
    }
}

pub(crate) fn of(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Result<Answer, Reason> {
    let loop_ = node::<ast::LoopExpr>(source, span).ok_or(Reason::NoNode)?;
    let body = loop_.loop_body().ok_or(Reason::NoNode)?;
    let mut stack = LoopStack {
        labels: vec![loop_label(loop_.syntax()).ok_or(Reason::NoNode)?],
        remaining_expansions: 32,
    };
    Ok(Answer::Holds(stack.stays_in_loop(sema, body.syntax(), 256)))
}
