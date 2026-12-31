use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::explicit_counter_loop",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};

use ra_ap_syntax::{
    SyntaxNode, TextRange,
    ast::{HasLoopBody, HasName},
};
use whippy_evidence::{Ask, Answer, Facts, Type, Want};

pub struct Site {
    pub range: TextRange,
    name: String,
    initializer: Ask,
    copy: Option<Ask>,
    start: String,
    typed: bool,
    iterable: Ask,
    iteration: Iteration,
    label: String,
    pattern: String,
}

enum Iteration {
    Borrow(String),
    Iterator(String),
    Range { text: String, take: Option<String> },
    Value(String),
}

impl Iteration {
    fn lower(expr: &ast::Expr) -> Option<Self> {
        if let ast::Expr::RefExpr(reference) = expr {
            let inner = reference.expr()?;
            let receiver = if matches!(inner, ast::Expr::PrefixExpr(_) | ast::Expr::BinExpr(_)) {
                format!("({inner})")
            } else {
                inner.to_string()
            };
            let method = if reference.mut_token().is_some() {
                "iter_mut"
            } else {
                "iter"
            };
            return Some(Self::Borrow(format!("{receiver}.{method}()")));
        }
        if let ast::Expr::RangeExpr(range) = expr {
            let take = range
                .to_string()
                .strip_prefix("0..")
                .filter(|end| !end.trim_start().starts_with('='))
                .map(|end| end.trim().to_owned());
            return Some(Self::Range {
                text: format!("({range})"),
                take,
            });
        }
        if let ast::Expr::MethodCallExpr(call) = expr
            && matches!(
                call.name_ref()?.text(),
                "iter"
                    | "iter_mut"
                    | "into_iter"
                    | "chars"
                    | "bytes"
                    | "enumerate"
                    | "map"
                    | "filter"
                    | "rev"
                    | "zip"
                    | "take"
                    | "skip"
            )
        {
            return Some(Self::Iterator(expr.to_string()));
        }
        Some(Self::Value(expr.to_string()))
    }

    fn snippet(&self, ty: &Type) -> String {
        match self {
            Self::Borrow(text) | Self::Iterator(text) | Self::Range { text, .. } => text.to_owned(),
            Self::Value(text) if matches!(ty, Type::Reference(_)) => format!("{text}.iter()"),
            Self::Value(text) => format!("{text}.into_iter()"),
        }
    }
}

impl Site {
    pub fn lower(node: &SyntaxNode) -> Vec<Self> {
        let Some(loop_expr) = ast::ForExpr::cast(node.clone()) else {
            return Vec::new();
        };
        let Some(body) = loop_expr.loop_body() else {
            return Vec::new();
        };
        body.syntax()
            .descendants()
            .filter_map(ast::BinExpr::cast)
            .filter(|update| update.op_token().is_some_and(|op| op.text() == "+="))
            .filter_map(|update| Self::counter(&loop_expr, &body, &update))
            .collect()
    }

    fn counter(
        loop_expr: &ast::ForExpr,
        body: &ast::BlockExpr,
        update: &ast::BinExpr,
    ) -> Option<Self> {
        let ast::Expr::PathExpr(lhs) = update.lhs()? else {
            return None;
        };
        let name = lhs.path()?.as_single_name_ref()?.text().to_string();
        if update.rhs()?.to_string() != "1"
            || update
                .syntax()
                .ancestors()
                .skip(1)
                .take_while(|n| n != body.syntax())
                .any(|n| {
                    conditional(&n)
                        || ast::ClosureExpr::can_cast(n.kind())
                        || ast::LetElse::can_cast(n.kind())
                })
        {
            return None;
        }
        for n in body.syntax().descendants() {
            if n.text_range().start() > update.syntax().text_range().end() {
                if reads(&n, &name) {
                    return None;
                }
            } else if ast::ContinueExpr::can_cast(n.kind())
                || binds(&n, &name)
                || (n != *update.syntax() && writes(&n, &name))
            {
                return None;
            }
        }
        let (initial, typed) = initial_value(loop_expr, &name)?;
        let arg = loop_expr.iterable()?;
        let label = loop_expr.label();
        let start = label
            .as_ref()
            .map_or(loop_expr.for_token()?.text_range().start(), |l| {
                l.syntax().text_range().start()
            });
        Some(Self {
            range: TextRange::new(start, arg.syntax().text_range().end()),
            name,
            copy: crate::manual_memcpy::Site::lower(loop_expr).map(|site| site.ask()),
            initializer: crate::ask(initial.syntax().text_range(), Want::Type),
            start: initial.to_string(),
            typed,
            iterable: crate::ask(arg.syntax().text_range(), Want::Type),
            iteration: Iteration::lower(&arg)?,
            label: label.map_or_else(String::new, |l| {
                format!("{}: ", l.to_string().trim_end_matches(':'))
            }),
            pattern: loop_expr.pat()?.to_string(),
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        [self.initializer, self.iterable]
            .into_iter()
            .chain(self.copy)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, String, String)> {
        // Clippy checks for a contiguous copy before considering counters.
        if let Some(copy) = self.copy
            && !matches!(facts.answer(copy.span, copy.want)?, Answer::Holds(false))
        {
            return None;
        }
        let Answer::Type(Type::Integer(ty)) =
            facts.answer(self.initializer.span, self.initializer.want)?
        else {
            return None;
        };
        let Answer::Type(iter_ty) = facts.answer(self.iterable.span, self.iterable.want)? else {
            return None;
        };
        let iter = self.iteration.snippet(iter_ty);
        let Self {
            name,
            label,
            pattern,
            start,
            ..
        } = self;
        let typed = self.typed && ty != "usize";
        let edit = if !typed && start == "0" {
            format!("{label}for ({name}, {pattern}) in {iter}.enumerate()")
        } else {
            let suffix = if typed && start.chars().all(|c| c.is_ascii_digit() || c == '_') {
                format!("_{ty}")
            } else {
                String::new()
            };
            if pattern == "_"
                && let Iteration::Range {
                    take: Some(end), ..
                } = &self.iteration
            {
                format!("{label}for {name} in ({start}{suffix}..).take({end})")
            } else {
                format!("{label}for ({name}, {pattern}) in ({start}{suffix}..).zip({iter})")
            }
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "explicit loop counter",
            },
            format!("the variable `{name}` is used as a loop counter"),
            edit,
        ))
    }
}

fn conditional(n: &SyntaxNode) -> bool {
    let kind = n.kind();
    ast::IfExpr::can_cast(kind) || ast::MatchExpr::can_cast(kind) || is_loop(n)
}
fn is_loop(n: &SyntaxNode) -> bool {
    let kind = n.kind();
    ast::LoopExpr::can_cast(kind) || ast::ForExpr::can_cast(kind) || ast::WhileExpr::can_cast(kind)
}
fn binds(n: &SyntaxNode, name: &str) -> bool {
    ast::IdentPat::cast(n.clone())
        .and_then(|id| id.name())
        .is_some_and(|id| id.text() == name)
}
fn reads(n: &SyntaxNode, name: &str) -> bool {
    ast::PathExpr::cast(n.clone()).is_some_and(|path| path.syntax().text() == name)
        || ast::MacroCall::cast(n.clone()).is_some_and(|call| {
            call.to_string()
                .split(|c: char| !c.is_alphanumeric() && c != '_')
                .any(|word| word == name)
        })
}
fn writes(n: &SyntaxNode, name: &str) -> bool {
    ast::RefExpr::cast(n.clone()).is_some_and(|r| {
        r.mut_token().is_some() && r.expr().is_some_and(|e| e.syntax().text() == name)
    }) || ast::BinExpr::cast(n.clone()).is_some_and(|b| {
        matches!(b.op_kind(), Some(ast::BinaryOp::Assignment { .. }))
            && b.lhs().is_some_and(|l| l.syntax().text() == name)
    })
}

fn initial_value(loop_expr: &ast::ForExpr, name: &str) -> Option<(ast::Expr, bool)> {
    let block = loop_expr
        .syntax()
        .ancestors()
        .find_map(ast::StmtList::cast)?;
    let range = loop_expr.syntax().text_range();
    let declaration = block
        .statements()
        .take_while(|s| s.syntax().text_range().end() <= range.start())
        .filter_map(|s| ast::LetStmt::cast(s.syntax().clone()))
        .filter(|s| s.pat().is_some_and(|pat| binds(pat.syntax(), name)))
        .last()?;
    let mut value = declaration.initializer();
    for n in block.syntax().descendants() {
        let r = n.text_range();
        if r.start() >= range.end() {
            if let Some(local) = ast::LetStmt::cast(n.clone())
                && n.parent().as_ref() == Some(block.syntax())
                && local.pat().is_some_and(|p| binds(p.syntax(), name))
            {
                if local
                    .initializer()
                    .is_some_and(|e| e.syntax().descendants().any(|d| reads(&d, name)))
                {
                    return None;
                }
                break;
            }
            if reads(&n, name) {
                return None;
            }
        } else if r.start() >= declaration.syntax().text_range().end() && r.end() <= range.start() {
            if is_loop(&n) {
                return None;
            }
            if writes(&n, name) {
                let assign = ast::BinExpr::cast(n.clone())?;
                if assign.op_token()?.text() != "="
                    || n.ancestors()
                        .skip(1)
                        .take_while(|a| a != block.syntax())
                        .any(|a| conditional(&a) || ast::ClosureExpr::can_cast(a.kind()))
                {
                    return None;
                }
                value = assign.rhs();
            }
        }
    }
    Some((value?, declaration.ty().is_some()))
}

#[cfg(test)]
#[path = "tests/explicit_counter_loop.rs"]
mod tests;
