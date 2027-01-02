use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Definition, Facts, Origin, Owner, Want};
use whippy_levels::{Level, Lint};

use crate::ask;

pub static LINT: Lint<'static> = Lint {
    name: "clippy::or_fun_call",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    call: TextRange,
    fallback: TextRange,
    fallback_source: String,
    map_value_source: Option<String>,
    indexed_base: Option<TextRange>,
    method: Method,
    nested: bool,
    cast_length: bool,
}

#[derive(Clone, Copy)]
enum Method {
    UnwrapOr,
    MapOr,
    OkOr,
    Or,
    And,
    GetOrInsert,
}

impl Method {
    fn from_name(name: &str) -> Option<Self> {
        match name {
            "unwrap_or" => Some(Self::UnwrapOr),
            "map_or" => Some(Self::MapOr),
            "ok_or" => Some(Self::OkOr),
            "or" => Some(Self::Or),
            "and" => Some(Self::And),
            "get_or_insert" => Some(Self::GetOrInsert),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::UnwrapOr => "unwrap_or",
            Self::MapOr => "map_or",
            Self::OkOr => "ok_or",
            Self::Or => "or",
            Self::And => "and",
            Self::GetOrInsert => "get_or_insert",
        }
    }

    fn supports(self, container: &str) -> bool {
        match self {
            Self::OkOr | Self::GetOrInsert => container == "option::Option",
            Self::UnwrapOr | Self::MapOr | Self::Or | Self::And => {
                matches!(container, "option::Option" | "result::Result")
            },
        }
    }
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        let name = call.name_ref()?;
        let method = Method::from_name(name.text())?;
        let mut arguments = call.arg_list()?.args();
        let fallback = arguments.next()?;
        let map_value = if matches!(method, Method::MapOr) {
            Some(arguments.next()?)
        } else {
            None
        };
        if arguments.next().is_some() {
            return None;
        }
        let fallback = crate::extraction::ungroup(fallback)?;
        let cast_length = matches!(method, Method::MapOr) && literal_string_length_cast(&fallback);
        let indexed_base = match &fallback {
            ast::Expr::IndexExpr(index)
                if matches!(method, Method::UnwrapOr)
                    && matches!(index.index()?, ast::Expr::RefExpr(_)) =>
            {
                Some(index.base()?.syntax().text_range())
            },
            _ => None,
        };
        if (!matches!(fallback, ast::Expr::CallExpr(_))
            && indexed_base.is_none()
            && !matches!(method, Method::UnwrapOr | Method::MapOr))
            || (matches!(fallback, ast::Expr::MethodCallExpr(_))
                && !matches!(method, Method::UnwrapOr))
            || (matches!(&fallback, ast::Expr::BlockExpr(block) if block.unsafe_token().is_some())
                && !matches!(method, Method::UnwrapOr))
            || (!eligible_fallback(&fallback) && indexed_base.is_none() && !cast_length)
            || fallback
                .syntax()
                .descendants()
                .any(|child| ast::MacroCall::can_cast(child.kind()))
        {
            return None;
        }
        Some(Self {
            range: TextRange::new(
                name.syntax().text_range().start(),
                call.syntax().text_range().end(),
            ),
            call: call.syntax().text_range(),
            fallback: fallback.syntax().text_range(),
            fallback_source: fallback.syntax().to_string(),
            map_value_source: map_value.map(|value| value.syntax().to_string()),
            indexed_base,
            method,
            nested: !matches!(fallback, ast::Expr::CallExpr(_)) && !cast_length,
            cast_length,
        })
    }

    #[must_use]
    pub fn questions(&self) -> [Ask; 3] {
        [
            ask(self.call, Want::Definition),
            ask(
                self.indexed_base.unwrap_or(self.fallback),
                if self.indexed_base.is_some() {
                    Want::Type
                } else {
                    Want::EagerFallback
                },
            ),
            ask(self.call, Want::StandardDefaultFallback),
        ]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let [definition, eager, default] = self.questions();
        let eligible = match self.indexed_base {
            Some(_) => crate::container_type::is_map(facts.answer(eager.span, eager.want)),
            None => facts.holds(eager.span, eager.want),
        };
        if !eligible
            || !matches!(
                facts.answer(default.span, default.want),
                Some(Answer::Holds(false))
            )
        {
            return None;
        }
        let Some(Answer::Definition(Definition::Method {
            owner:
                Owner::Inherent {
                    origin: Origin::Builtin,
                    path,
                },
            name,
        })) = facts.answer(definition.span, definition.want)
        else {
            return None;
        };
        (name == self.method.name()
            && self.method.supports(path)
            && (!self.nested || path == "option::Option"))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: match self.method {
                    Method::UnwrapOr => "function call inside of `unwrap_or`",
                    Method::MapOr => "function call inside of `map_or`",
                    Method::OkOr => "function call inside of `ok_or`",
                    Method::Or => "function call inside of `or`",
                    Method::And => "function call inside of `and`",
                    Method::GetOrInsert => "function call inside of `get_or_insert`",
                },
            })
    }

    /// Build a lazy map_or edit for the narrowly recognized string length cast.
    #[must_use]
    pub fn cast_edit(&self, facts: &Facts) -> Option<String> {
        if !self.cast_length || !matches!(self.method, Method::MapOr) {
            return None;
        }
        self.check(facts)?;
        let [definition, ..] = self.questions();
        let Some(Answer::Definition(Definition::Method {
            owner: Owner::Inherent {
                origin: Origin::Builtin,
                path,
            },
            name,
        })) = facts.answer(definition.span, definition.want)
        else {
            return None;
        };
        if name != "map_or" {
            return None;
        }
        let closure = match path.as_str() {
            "option::Option" => "||",
            "result::Result" => "|_|",
            _ => return None,
        };
        let map_value = self.map_value_source.as_deref()?;
        Some(format!(
            "map_or_else({closure} {}, {map_value})",
            self.fallback_source
        ))
    }
}

fn eligible_fallback(expression: &ast::Expr) -> bool {
    match expression {
        ast::Expr::CallExpr(_) => true,
        ast::Expr::MethodCallExpr(_) => literal_string_to_string(expression),
        ast::Expr::BlockExpr(block) => {
            (block.modifier().is_none()
                && block.const_token().is_none()
                && block.syntax().descendants().any(|child| {
                    ast::CallExpr::can_cast(child.kind())
                        || ast::MethodCallExpr::can_cast(child.kind())
                })
                && !block
                    .syntax()
                    .descendants()
                    .any(|child| ast::ClosureExpr::can_cast(child.kind())))
                || unsafe_tail_call(block)
        },
        ast::Expr::BinExpr(binary) => {
            binary.op_kind() == Some(ast::BinaryOp::ArithOp(ast::ArithOp::Add))
                && binary.syntax().descendants().any(|child| {
                    ast::CallExpr::can_cast(child.kind())
                        || ast::MethodCallExpr::can_cast(child.kind())
                })
        },
        _ => false,
    }
}

fn unsafe_tail_call(block: &ast::BlockExpr) -> bool {
    if block.unsafe_token().is_none() || block.const_token().is_some() {
        return false;
    }
    let Some(body) = block.stmt_list() else {
        return false;
    };
    if body.statements().next().is_some()
        || body.syntax().descendants().any(|node| {
            ast::ReturnExpr::can_cast(node.kind())
                || ast::ClosureExpr::can_cast(node.kind())
                || ast::TryExpr::can_cast(node.kind())
                || ast::AwaitExpr::can_cast(node.kind())
                || ast::BreakExpr::can_cast(node.kind())
                || ast::ContinueExpr::can_cast(node.kind())
        })
    {
        return false;
    }
    matches!(body.tail_expr(), Some(ast::Expr::CallExpr(call))
        if call.arg_list().is_some_and(|args| args.args().next().is_some()))
}

fn literal_string_to_string(expression: &ast::Expr) -> bool {
    let ast::Expr::MethodCallExpr(call) = expression else {
        return false;
    };
    if !call
        .name_ref()
        .is_some_and(|name| name.text() == "to_string")
        || !call
            .arg_list()
            .is_some_and(|args| args.args().next().is_none())
    {
        return false;
    }
    matches!(
        call.receiver().and_then(|receiver| crate::extraction::ungroup(receiver)),
        Some(ast::Expr::Literal(literal)) if matches!(literal.kind(), ast::LiteralKind::String(_))
    )
}

fn literal_string_length_cast(expression: &ast::Expr) -> bool {
    let ast::Expr::CastExpr(cast) = expression else {
        return false;
    };
    if !cast
        .ty()
        .is_some_and(|ty| ty.syntax().text().to_string().trim() == "i32")
    {
        return false;
    }
    let Some(ast::Expr::MethodCallExpr(length)) =
        cast.expr().and_then(crate::extraction::ungroup)
    else {
        return false;
    };
    if !length
        .name_ref()
        .is_some_and(|name| name.text() == "len")
        || !length
            .arg_list()
            .is_some_and(|args| args.args().next().is_none())
    {
        return false;
    }
    let Some(ast::Expr::MethodCallExpr(to_string)) =
        length.receiver().and_then(crate::extraction::ungroup)
    else {
        return false;
    };
    to_string
        .name_ref()
        .is_some_and(|name| name.text() == "to_string")
        && to_string
            .arg_list()
            .is_some_and(|args| args.args().next().is_none())
        && matches!(
            to_string
                .receiver()
                .and_then(crate::extraction::ungroup),
            Some(ast::Expr::Literal(literal))
                if matches!(literal.kind(), ast::LiteralKind::String(_))
        )
}

#[cfg(test)]
#[path = "tests/or_fun_call.rs"]
mod tests;

/// Only offer the Option closure shape after resolving the standard method.
pub fn nested_edit(call: &ast::MethodCallExpr) -> Option<String> {
    let mut args = call.arg_list()?.args();
    let first = args.next()?;
    if !matches!(
        first,
        ast::Expr::BlockExpr(_)
            | ast::Expr::BinExpr(_)
            | ast::Expr::IndexExpr(_)
            | ast::Expr::MethodCallExpr(_)
    ) {
        return None;
    }
    let lazy = if let ast::Expr::BlockExpr(block) = &first
        && let Some(body) = block.stmt_list()
        && body.statements().next().is_none()
        && let Some(ast::Expr::CallExpr(inner)) = body.tail_expr()
        && inner.arg_list()?.args().next().is_none()
        && let Some(ast::Expr::PathExpr(path)) = inner.expr()
    {
        path.syntax().to_string()
    } else {
        format!("|| {}", first.syntax())
    };
    match call.name_ref()?.text() {
        "unwrap_or" => Some(format!("unwrap_or_else({lazy})")),
        "map_or" => Some(format!("map_or_else({lazy}, {})", args.next()?.syntax())),
        _ => None,
    }
}
