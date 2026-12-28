use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, WalkEvent,
    ast::{self, HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::cognitive_complexity",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Body {
    range: TextRange,
    limit: Option<u64>,
    score: u64,
}

#[derive(Clone, Copy)]
enum ReturnStyle {
    Result,
    Other,
    Unresolved,
}

impl Body {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let (body, range, style) = if let Some(function) = ast::Fn::cast(node.clone()) {
            if function
                .attrs()
                .any(|attr| attr.as_simple_atom().as_deref() == Some("test"))
            {
                return None;
            }
            let style = function
                .ret_type()
                .map_or(ReturnStyle::Other, |output| return_style(output.ty()));
            (
                ast::Expr::BlockExpr(function.body()?),
                function.name()?.syntax().text_range(),
                style,
            )
        } else {
            let closure = ast::ClosureExpr::cast(node.clone())?;
            let parameters = closure.param_list()?;
            let style = return_style(closure.ret_type().and_then(|output| output.ty()));
            (closure.body()?, parameters.syntax().text_range(), style)
        };
        Some(Self {
            range,
            limit: node.ancestors().find_map(|owner| written_limit(&owner)),
            score: score(body.syntax(), style)?,
        })
    }

    #[must_use]
    pub fn check(&self, default_limit: u64) -> Option<Candidate> {
        let limit = self.limit.unwrap_or(default_limit);
        (self.score > limit).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "the function has a high cognitive complexity",
        })
    }
}

fn written_limit(owner: &SyntaxNode) -> Option<u64> {
    owner
        .children()
        .filter_map(ast::Attr::cast)
        .find_map(|attr| {
            let ast::Meta::KeyValueMeta(meta) = attr.meta()? else {
                return None;
            };
            let path = meta.path()?;
            if path.segment()?.name_ref()?.text() != "cognitive_complexity"
                || path.qualifier()?.as_single_name_ref()?.text() != "clippy"
            {
                return None;
            }
            let ast::Expr::Literal(literal) = meta.expr()? else {
                return None;
            };
            let ast::LiteralKind::String(string) = literal.kind() else {
                return None;
            };
            string.value().ok()?.parse().ok()
        })
}

fn return_style(ty: Option<ast::Type>) -> ReturnStyle {
    match ty {
        Some(ast::Type::PathType(path)) => {
            let Some(path) = path.path() else {
                return ReturnStyle::Unresolved;
            };
            let Some(name) = path.segment().and_then(|segment| segment.name_ref()) else {
                return ReturnStyle::Unresolved;
            };
            if name.text() == "Result" {
                ReturnStyle::Result
            } else if path.qualifier().is_none()
                && matches!(
                    name.text(),
                    "Option"
                        | "bool"
                        | "char"
                        | "str"
                        | "f32"
                        | "f64"
                        | "u8"
                        | "u16"
                        | "u32"
                        | "u64"
                        | "u128"
                        | "usize"
                        | "i8"
                        | "i16"
                        | "i32"
                        | "i64"
                        | "i128"
                        | "isize"
                )
            {
                ReturnStyle::Other
            } else {
                ReturnStyle::Unresolved
            }
        },
        Some(ast::Type::ParenType(ty)) => return_style(ty.ty()),
        Some(
            ast::Type::TupleType(_)
            | ast::Type::RefType(_)
            | ast::Type::PtrType(_)
            | ast::Type::ArrayType(_)
            | ast::Type::SliceType(_)
            | ast::Type::FnPtrType(_)
            | ast::Type::NeverType(_),
        ) => ReturnStyle::Other,
        Some(
            ast::Type::DynTraitType(_)
            | ast::Type::ForType(_)
            | ast::Type::ImplTraitType(_)
            | ast::Type::InferType(_)
            | ast::Type::MacroType(_)
            | ast::Type::PatternType(_),
        )
        | None => ReturnStyle::Unresolved,
    }
}

fn score(body: &SyntaxNode, style: ReturnStyle) -> Option<u64> {
    let mut complexity = 1u64;
    let mut returns = 0u64;
    let mut previous_return = false;
    let mut walk = body.preorder();
    while let Some(event) = walk.next() {
        let WalkEvent::Enter(node) = event else {
            continue;
        };
        if ast::Item::can_cast(node.kind())
            || (&node != body
                && (ast::ClosureExpr::can_cast(node.kind())
                    || ast::BlockExpr::cast(node.clone()).is_some_and(|block| {
                        block.async_token().is_some() || block.const_token().is_some()
                    })))
        {
            walk.skip_subtree();
            continue;
        }
        if ast::Attr::cast(node.clone())
            .is_some_and(|attr| matches!(attr.simple_name().as_deref(), Some("cfg" | "cfg_attr")))
        {
            return None;
        }
        let Some(expr) = ast::Expr::cast(node) else {
            continue;
        };
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only branch and return expressions change this metric"
        )]
        match &expr {
            ast::Expr::IfExpr(_)
            | ast::Expr::ForExpr(_)
            | ast::Expr::WhileExpr(_)
            | ast::Expr::AwaitExpr(_) => {
                complexity = complexity.saturating_add(1);
            },
            ast::Expr::TryExpr(_) => {
                complexity = complexity.saturating_add(1);
                returns = returns.saturating_add(1);
            },
            ast::Expr::MatchExpr(matching) => {
                if let Some(list) = matching.match_arm_list() {
                    let mut arms = 0u64;
                    for arm in list.arms() {
                        arms = arms.saturating_add(1);
                        complexity = complexity.saturating_add(u64::from(arm.guard().is_some()));
                    }
                    complexity = complexity.saturating_add(u64::from(arms > 1));
                }
            },
            ast::Expr::ReturnExpr(_) if !previous_return => returns = returns.saturating_add(1),
            _ => {},
        }
        if !matches!(expr, ast::Expr::ParenExpr(_)) {
            previous_return = matches!(expr, ast::Expr::ReturnExpr(_));
        }
    }

    let adjusted = |discount| complexity.checked_sub(discount).unwrap_or(complexity);
    let score = match style {
        ReturnStyle::Result => adjusted(returns),
        ReturnStyle::Other => adjusted(returns.div_euclid(2)),
        ReturnStyle::Unresolved => adjusted(returns).min(adjusted(returns.div_euclid(2))),
    };
    Some(score)
}

#[cfg(test)]
#[path = "tests/cognitive_complexity.rs"]
mod tests;
