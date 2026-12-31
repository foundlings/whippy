use crate::{
    SourceEdit,
    option_transform::{closure, empty_blocks},
    written_msrv::{self, Msrv},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, MapOr, Want};
use ra_ap_syntax::{Edition, SyntaxNode, TextRange, TextSize};
use ra_ap_syntax::{
    AstNode, ast,
    ast::{HasArgList, HasName},
};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_map_or",
    groups: &["clippy::all", "clippy::style", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

#[must_use]
fn lower(call: &ast::MethodCallExpr) -> Option<Comparison> {
    if call.name_ref()?.text() != "map_or" {
        return None;
    }
    if matches!(
        crate::extraction::ungroup(call.receiver()?),
        Some(ast::Expr::MacroExpr(_))
    ) {
        return None;
    }
    let args = call.arg_list()?;
    let mut args = args.args();
    let fallback = args.next()?;
    let mapping = args.next()?;
    if args.next().is_some() {
        return None;
    }
    let ast::Expr::Literal(literal) = fallback else {
        return None;
    };
    let ast::LiteralKind::Bool(fallback_true) = literal.kind() else {
        return None;
    };
    let (parameter, body) = closure(mapping)?;
    let ast::Pat::IdentPat(parameter) = parameter else {
        return None;
    };
    let parameter_name = parameter.name()?.text().to_string();
    let body = if let ast::Expr::BlockExpr(block) = &body {
        if block.modifier().is_some()
            || block.label().is_some()
            || !block.statements().all(|stmt| {
                matches!(stmt,
                    ast::Stmt::LetStmt(binding)
                        if matches!(binding.pat(), Some(ast::Pat::WildcardPat(_)))
                            && binding.ty().is_none()
                            && binding.let_else().is_none()
                            && matches!(binding.initializer(), Some(ast::Expr::Literal(_)))
                )
            })
        {
            return None;
        }
        empty_blocks(block.tail_expr()?)?
    } else {
        empty_blocks(body)?
    };
    let ast::Expr::BinExpr(comparison) = body else {
        return None;
    };
    let ast::BinaryOp::CmpOp(ast::CmpOp::Eq { negated }) = comparison.op_kind()? else {
        return None;
    };
    if negated != fallback_true {
        return None;
    }
    let left = comparison.lhs()?;
    let right = comparison.rhs()?;
    let left_is_parameter = left.syntax().text().to_string() == parameter_name;
    let right_is_parameter = right.syntax().text().to_string() == parameter_name;
    let stable_other = if left_is_parameter {
        &right
    } else if right_is_parameter {
        &left
    } else {
        return None;
    };
    if !matches!(stable_other, ast::Expr::Literal(_)) {
        return None;
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only casts and method receivers need wrapping here"
    )]
    let wrap = call
        .syntax()
        .parent()
        .and_then(ast::Expr::cast)
        .is_some_and(|parent| match parent {
            ast::Expr::BinExpr(_) | ast::Expr::PrefixExpr(_) | ast::Expr::CastExpr(_) => true,
            ast::Expr::MethodCallExpr(outer) => outer
                .receiver()
                .is_some_and(|recv| recv.syntax() == call.syntax()),
            _ => false,
        });
    Some(Comparison {
        receiver: call.receiver()?.syntax().text().to_string(),
        other: stable_other.syntax().text().to_string(),
        wrap,
    })
}

pub struct Site {
    pub range: TextRange,
    method: TextRange,
    fallback: TextRange,
    default_true: bool,
    comparison: Option<Comparison>,
    msrv: Msrv,
}

struct Comparison {
    receiver: String,
    other: String,
    wrap: bool,
}

impl Site {
    fn from_call(call: &ast::MethodCallExpr, offset: TextSize, scope: &SyntaxNode) -> Option<Self> {
        let method = call.name_ref()?;
        if method.text() != "map_or"
            || matches!(
                crate::extraction::ungroup(call.receiver()?),
                Some(ast::Expr::MacroExpr(_))
            )
        {
            return None;
        }
        let mut args = call.arg_list()?.args();
        let default = args.next()?;
        let mapping = args.next()?;
        if args.next().is_some() {
            return None;
        }
        let ast::Expr::Literal(literal) = &default else {
            return None;
        };
        let ast::LiteralKind::Bool(default_true) = literal.kind() else {
            return None;
        };
        Some(Self {
            range: crate::code_range(call.syntax()).checked_add(offset)?,
            method: method.syntax().text_range().checked_add(offset)?,
            fallback: TextRange::new(
                default.syntax().text_range().start(),
                mapping.syntax().text_range().start(),
            )
            .checked_add(offset)?,
            default_true,
            comparison: lower(call),
            msrv: written_msrv::inherited(scope)?,
        })
    }

    pub fn collect(node: &SyntaxNode, edition: Edition, sites: &mut Vec<Self>) {
        if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            sites.extend(Self::from_call(&call, TextSize::default(), node));
            return;
        }
        let Some(tree) = ast::TokenTree::cast(node.clone()) else {
            return;
        };
        let Some(parent) = node.parent().and_then(ast::MacroCall::cast) else {
            return;
        };
        if !parent
            .path()
            .and_then(|path| path.segment()?.name_ref())
            .is_some_and(|name| matches!(name.text(), "assert" | "debug_assert"))
            || !node.text().to_string().contains("map_or")
        {
            return;
        }
        let (Some(open), Some(close)) = (tree.syntax().first_token(), tree.syntax().last_token())
        else {
            return;
        };
        if open.text_range().end() > close.text_range().start() {
            return;
        }
        let Some(relative) = TextRange::new(open.text_range().end(), close.text_range().start())
            .checked_sub(node.text_range().start())
        else {
            return;
        };
        let source = node.text().slice(relative).to_string();
        let parsed = ast::Expr::parse(&format!("f({source})"), edition);
        if !parsed.errors().is_empty() {
            return;
        }
        let Some(ast::Expr::CallExpr(wrapper)) = ast::Expr::cast(parsed.syntax_node()) else {
            return;
        };
        let Some(condition) = wrapper.arg_list().and_then(|args| args.args().next()) else {
            return;
        };
        let Some(offset) = open
            .text_range()
            .end()
            .checked_sub(TextSize::from(2))
        else {
            return;
        };
        for call in condition
            .syntax()
            .descendants()
            .filter_map(ast::MethodCallExpr::cast)
        {
            sites.extend(Self::from_call(&call, offset, node));
        }
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.range, Want::MapOr)
    }

    #[must_use]
    pub fn check(
        &self,
        facts: &Facts,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<(Candidate, Vec<SourceEdit>)> {
        let ask = self.question();
        let Answer::MapOr(Some(kind)) = facts.answer(ask.span, ask.want)? else {
            return None;
        };
        let candidate = Candidate {
            range: self.range,
            lint: &LINT,
            message: "this `map_or` can be simplified",
        };
        if matches!(kind, MapOr::ComparableOption | MapOr::ComparableResult)
            && let Some(comparison) = &self.comparison
        {
            let variant = if *kind == MapOr::ComparableOption {
                "Some"
            } else {
                "Ok"
            };
            let op = if self.default_true { "!=" } else { "==" };
            let mut replacement = format!(
                "{} {op} {variant}({})",
                comparison.receiver, comparison.other
            );
            if comparison.wrap {
                replacement = format!("({replacement})");
            }
            return Some((
                candidate,
                vec![SourceEdit {
                    range: self.range,
                    replacement,
                }],
            ));
        }
        let (method, minimum) = match (kind, self.default_true) {
            (MapOr::Option | MapOr::ComparableOption, true) => ("is_none_or", (1, 82)),
            (MapOr::Option | MapOr::ComparableOption, false) => ("is_some_and", (1, 70)),
            (MapOr::Result | MapOr::ComparableResult, false) => ("is_ok_and", (1, 70)),
            (MapOr::Result | MapOr::ComparableResult, true) => return None,
        };
        let version = match self.msrv {
            Msrv::Explicit(major, minor) => Some((u64::from(major), u64::from(minor))),
            Msrv::Unspecified => {
                if let Some(text) = configured {
                    let (major, minor) = written_msrv::parse(text)?;
                    Some((u64::from(major), u64::from(minor)))
                } else {
                    manifest
                }
            },
        };
        if version.is_some_and(|v| v < minimum) {
            return None;
        }
        Some((
            candidate,
            vec![
                SourceEdit {
                    range: self.method,
                    replacement: method.into(),
                },
                SourceEdit {
                    range: self.fallback,
                    replacement: String::new(),
                },
            ],
        ))
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_map_or.rs"]
mod tests;
