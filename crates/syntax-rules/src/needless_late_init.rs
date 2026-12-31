//! Report a simple uninitialized local assigned by every branch of a following conditional.
use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::needless_late_init",
    groups: &["clippy::default", "clippy::style", "clippy::all"],
    default: Level::Warn,
};

use crate::{
    assignment_syntax::{Assignment, local_name},
    tail_position::unparenthesized,
};
use ra_ap_syntax::{
    TextRange,
    ast::{Expr, HasAttrs},
};
use whippy_evidence::{Ask, Answer, Facts, Span, Want};

pub struct Site {
    pub range: TextRange,
    exits: Vec<Ask>,
    drops: Vec<(Ask, Ask)>,
}

fn question(n: &SyntaxNode, want: Want) -> Ask {
    let r = n.text_range();
    Ask {
        span: Span {
            start: r.start().into(),
            end: r.end().into(),
        },
        want,
    }
}

fn binding(local: &ast::LetStmt) -> Option<ast::IdentPat> {
    if local.initializer().is_some() || local.attrs().next().is_some() {
        return None;
    }
    let ast::Pat::IdentPat(p) = local.pat()? else {
        return None;
    };
    (p.mut_token().is_none() && p.ref_token().is_none() && p.pat().is_none()).then_some(p)
}

fn mentions(node: &SyntaxNode, name: &str) -> bool {
    node.descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .any(|t| t.text() == name)
}

fn usage(local: &ast::LetStmt, name: &str, site: &mut Site) -> Option<Expr> {
    let mut next = local.syntax().next_sibling();
    while let Some(node) = next {
        if mentions(&node, name) {
            return unparenthesized(if let Some(stmt) = ast::ExprStmt::cast(node.clone()) {
                stmt.expr()?
            } else {
                Expr::cast(node)?
            });
        }
        if let Some(other) = ast::LetStmt::cast(node.clone()) {
            site.drops.push((
                question(local.pat()?.syntax(), Want::OrderedDrop),
                question(other.pat()?.syntax(), Want::OrderedDrop),
            ));
        }
        next = node.next_sibling();
    }
    None
}

impl Site {
    pub fn asks(&self) -> impl Iterator<Item = Ask> + '_ {
        self.exits
            .iter()
            .copied()
            .chain(self.drops.iter().flat_map(|&(a, b)| [a, b]))
    }

    #[must_use]
    pub fn resolve(&self, facts: Option<&Facts>) -> Option<Candidate> {
        let quiet = |q: Ask| {
            matches!(
                facts.and_then(|f| f.answer(q.span, q.want)),
                Some(Answer::Holds(false))
            )
        };
        if self.drops.iter().any(|&(a, b)| !quiet(a) && !quiet(b))
            || self
                .exits
                .iter()
                .any(|q| !facts.is_some_and(|f| f.holds(q.span, q.want)))
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "unneeded late initialization",
        })
    }

    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let local = ast::LetStmt::cast(node.clone())?;
        let name = binding(&local)?.name()?;
        let mut site = Self {
            range: node.text_range(),
            exits: Vec::new(),
            drops: Vec::new(),
        };
        let expr = usage(&local, name.text(), &mut site)?;
        let mut common = None;
        for arm in branches(expr.clone())? {
            let Some(group) = suffix(&arm, &mut site.exits)? else {
                continue;
            };
            if common.as_ref().is_some_and(|g| g != &group) {
                return None;
            }
            common = Some(group);
        }
        let group = common?;
        if !group.iter().any(|n| n == name.text()) {
            return None;
        }
        if group.len() > 1 {
            // Only the last declaration can see every member in its own block.
            if local.ty().is_some() {
                return None;
            }
            for other in group.iter().filter(|n| *n != name.text()) {
                let before = std::iter::successors(node.prev_sibling(), SyntaxNode::prev_sibling)
                    .find(|n| mentions(n, other))?;
                let decl = ast::LetStmt::cast(before)?;
                if binding(&decl)?.name()?.text() != other.as_str()
                    || decl.ty().is_some()
                    || usage(&decl, other, &mut site)?.syntax() != expr.syntax()
                {
                    return None;
                }
            }
            site.range = expr.syntax().text_range();
        }
        Some(site)
    }
}

fn branches(mut expr: Expr) -> Option<Vec<Expr>> {
    let mut arms = Vec::new();
    while let Expr::IfExpr(branch) = expr {
        if branch
            .condition()?
            .syntax()
            .descendants()
            .any(|n| ast::LetExpr::can_cast(n.kind()))
        {
            return None;
        }
        arms.push(Expr::BlockExpr(branch.then_branch()?));
        expr = match branch.else_branch()? {
            ast::ElseBranch::IfExpr(next) => Expr::IfExpr(next),
            ast::ElseBranch::Block(last) => Expr::BlockExpr(last),
        };
    }
    if let Expr::MatchExpr(branch) = expr {
        return branch
            .match_arm_list()?
            .arms()
            .map(|arm| arm.expr())
            .collect();
    }
    if arms.is_empty() && !matches!(expr, Expr::BinExpr(_)) {
        return None;
    }
    arms.push(expr);
    Some(arms)
}

// A later read prevents moving the earlier assignment into a tuple.
fn suffix(arm: &Expr, exits: &mut Vec<Ask>) -> Option<Option<Vec<String>>> {
    let mut expressions = Vec::new();
    if let Expr::BlockExpr(block) = arm {
        let body = block.stmt_list()?;
        if let Some(tail) = body.tail_expr() {
            expressions.push(tail)
        } else {
            let statements: Vec<_> = body.statements().collect();
            for stmt in statements.into_iter().rev() {
                let ast::Stmt::ExprStmt(stmt) = stmt else {
                    break;
                };
                expressions.push(stmt.expr()?);
            }
        }
    } else {
        expressions.push(arm.clone())
    }
    let mut names = Vec::new();
    let mut used = std::collections::HashSet::new();
    for expr in expressions {
        if names.is_empty() {
            #[expect(
                clippy::wildcard_enum_match_arm,
                reason = "All other expressions still require the assignment check below"
            )]
            match &expr {
                Expr::ReturnExpr(_) | Expr::BreakExpr(_) | Expr::ContinueExpr(_) => {
                    return Some(None);
                },
                Expr::MacroExpr(call) => {
                    exits.push(question(call.macro_call()?.syntax(), Want::LoopMacro));
                    return Some(None);
                },
                _ => {},
            }
        }
        let Some(a) = Assignment::lower(expr.syntax()).filter(Assignment::plain) else {
            break;
        };
        let Some(name) = local_name(&a.target) else {
            break;
        };
        if !used.insert(name.clone()) {
            break;
        }
        used.extend(
            a.value
                .syntax()
                .descendants()
                .filter_map(ast::NameRef::cast)
                .map(|n| n.text().to_owned()),
        );
        names.push(name);
    }
    if names.is_empty()
        || arm
            .syntax()
            .descendants()
            .filter_map(ast::IdentPat::cast)
            .filter_map(|p| p.name())
            .any(|p| names.iter().any(|n| n == p.text()))
    {
        return None;
    }
    Some(Some(names))
}

#[cfg(test)]
#[path = "tests/needless_late_init.rs"]
mod tests;
