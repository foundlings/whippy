use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, WalkEvent, T,
    ast::{self, HasArgList, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Definition, Facts, Origin, Span, StandardItem, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_wraps",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(function: &ast::Fn, shadowed: impl Fn(&str) -> bool) -> Option<Candidate> {
    if !eligible(function)
        || function
            .visibility()
            .is_some_and(|vis| vis.visibility_inner().is_none())
    {
        return None;
    }
    let body = crate::function_body(function)?;
    let ast::Type::PathType(output) = function.ret_type()?.ty()? else {
        return None;
    };
    let path = output.path()?;
    let spelling = path.segment()?.name_ref()?;
    let (constructor, message) = match spelling.text() {
        "Option" => (
            "Some",
            "this function's return value is unnecessarily wrapped by `Option`",
        ),
        "Result" => ("Ok", RESULT_MESSAGE),
        _ => return None,
    };
    if let Some(prefix) = path.qualifier() {
        let prefix = prefix.syntax().text().to_string();
        if prefix.split("::").next().is_some_and(&shadowed)
            || !matches!(
                (prefix.as_str(), constructor),
                ("std::option" | "core::option", "Some") | ("std::result" | "core::result", "Ok")
            )
        {
            return None;
        }
    } else if shadowed(spelling.text()) {
        return None;
    }
    let statements = body.stmt_list()?;
    if !safe_exits(&body, constructor, shadowed(constructor)) {
        return None;
    }
    if !wrapped(statements.tail_expr()?, constructor, shadowed(constructor)) {
        return None;
    }
    let unit = matches!(crate::method_signature::arguments(&path).next(),
        Some(ast::Type::TupleType(tuple)) if tuple.fields().next().is_none());
    Some(Candidate {
        lint: &LINT,
        range: signature(function)?,
        message: if unit { UNIT_MESSAGE } else { message },
    })
}

fn signature(function: &ast::Fn) -> Option<TextRange> {
    Some(TextRange::new(
        crate::item_span(function.syntax())?.start(),
        function.ret_type()?.syntax().text_range().end(),
    ))
}

fn safe_exits(body: &ast::BlockExpr, constructor: &str, shadowed: bool) -> bool {
    let mut walk = body.syntax().preorder();
    while let Some(event) = walk.next() {
        let WalkEvent::Enter(node) = event else {
            continue;
        };
        let kind = node.kind();
        if ast::ClosureExpr::can_cast(kind) || ast::Fn::can_cast(kind) {
            walk.skip_subtree();
        } else if ast::TryExpr::can_cast(kind) || ast::MacroCall::can_cast(kind) {
            return false;
        } else if let Some(expression) = ast::ReturnExpr::cast(node)
            && !expression
                .expr()
                .is_some_and(|value| wrapped(value, constructor, shadowed))
        {
            return false;
        }
    }
    true
}

fn exit(list: ast::StmtList) -> Option<ast::Expr> {
    list.tail_expr().or_else(|| {
        let ast::Stmt::ExprStmt(last) = list.statements().last()? else {
            return None;
        };
        last.expr()
            .filter(|expr| matches!(expr, ast::Expr::ReturnExpr(_)))
    })
}

#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "only written wrapper calls and their tail positions are recognized"
)]
fn wrapped(expression: ast::Expr, constructor: &str, shadowed: bool) -> bool {
    match expression {
        ast::Expr::ParenExpr(expression) => expression
            .expr()
            .is_some_and(|value| wrapped(value, constructor, shadowed)),
        ast::Expr::BlockExpr(block) => block
            .stmt_list()
            .and_then(exit)
            .is_some_and(|value| wrapped(value, constructor, shadowed)),
        ast::Expr::ReturnExpr(expression) => expression
            .expr()
            .is_some_and(|value| wrapped(value, constructor, shadowed)),
        ast::Expr::IfExpr(branch) => {
            branch
                .then_branch()
                .as_ref()
                .and_then(ast::BlockExpr::stmt_list)
                .and_then(exit)
                .is_some_and(|value| wrapped(value, constructor, shadowed))
                && match branch.else_branch() {
                    Some(ast::ElseBranch::Block(block)) => {
                        wrapped(block.into(), constructor, shadowed)
                    },
                    Some(ast::ElseBranch::IfExpr(branch)) => {
                        wrapped(branch.into(), constructor, shadowed)
                    },
                    None => false,
                }
        },
        ast::Expr::CallExpr(call) => {
            let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
                return false;
            };
            let (Some(path), Some(args)) = (callee.path(), call.arg_list()) else {
                return false;
            };
            if args.args().count() != 1 {
                return false;
            }
            let Some(name) = path.segment().as_ref().and_then(ast::PathSegment::name_ref) else {
                return false;
            };
            if name.text() != constructor {
                return false;
            }
            match path.qualifier() {
                None => !shadowed,
                Some(prefix) => matches!(
                    (prefix.syntax().text().to_string().as_str(), constructor),
                    ("std::option::Option" | "core::option::Option", "Some")
                        | ("std::result::Result" | "core::result::Result", "Ok")
                ),
            }
        },
        _ => false,
    }
}

pub const MACROS: &[&str] = &["assert", "assert_eq", "assert_ne"];

/// Direct success tails which need type, reachability or macro evidence.
pub struct CheckedResult {
    pub range: TextRange,
    returned: Span,
    constructor: Span,
    payload: Span,
    public_name: Option<Span>,
    assertions: Vec<Span>,
}

fn span(node: &SyntaxNode) -> Span {
    let range = node.text_range();
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

fn eligible(function: &ast::Fn) -> bool {
    let owner = function
        .syntax()
        .parent()
        .as_ref()
        .and_then(SyntaxNode::parent);
    function.async_token().is_none()
        && !owner
            .as_ref()
            .is_some_and(|item| ast::Trait::can_cast(item.kind()))
        && !owner
            .and_then(ast::Impl::cast)
            .is_some_and(|item| item.trait_().is_some())
}

fn assertions(body: &ast::BlockExpr) -> Option<Vec<Span>> {
    let mut calls = Vec::new();
    let mut walk = body.syntax().preorder();
    while let Some(event) = walk.next() {
        let WalkEvent::Enter(node) = event else {
            continue;
        };
        let kind = node.kind();
        if ast::ClosureExpr::can_cast(kind) || ast::Fn::can_cast(kind) {
            // Returns from a nested callable cannot exit this function.
            walk.skip_subtree();
        } else if ast::TryExpr::can_cast(kind) || ast::ReturnExpr::can_cast(kind) {
            return None;
        } else if let Some(call) = ast::MacroCall::cast(node) {
            let name = call.path()?.segment()?.name_ref()?;
            if !MACROS.contains(&name.text())
                || call
                    .token_tree()?
                    .syntax()
                    .descendants_with_tokens()
                    .any(|token| matches!(token.kind(), T![?] | T![return] | T![break] | T![!]))
            {
                return None;
            }
            calls.push(span(call.syntax()));
            walk.skip_subtree();
        }
    }
    Some(calls)
}

impl CheckedResult {
    #[must_use]
    pub fn lower(function: &ast::Fn) -> Option<Self> {
        if !eligible(function) {
            return None;
        }
        let returned = function.ret_type()?.ty()?;
        let body = crate::function_body(function)?;
        let ast::Expr::CallExpr(call) = body.stmt_list()?.tail_expr()? else {
            return None;
        };
        let ast::Expr::PathExpr(callee) = call.expr()? else {
            return None;
        };
        if callee.path()?.segment()?.name_ref()?.text() != "Ok"
            || call.arg_list()?.args().count() != 1
        {
            return None;
        }
        let public_name = if function
            .visibility()
            .is_some_and(|vis| vis.visibility_inner().is_none())
        {
            Some(span(function.name()?.syntax()))
        } else {
            None
        };
        Some(Self {
            range: signature(function)?,
            returned: span(returned.syntax()),
            constructor: span(callee.syntax()),
            payload: span(call.arg_list()?.args().next()?.syntax()),
            public_name,
            assertions: assertions(&body)?,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        [
            Ask {
                span: self.returned,
                want: Want::ResultReturn,
            },
            Ask {
                span: self.constructor,
                want: Want::StandardItem(StandardItem::ResultOk),
            },
            Ask {
                span: self.payload,
                want: Want::Unit,
            },
        ]
        .into_iter()
        .chain(self.public_name.map(|span| Ask {
            span,
            want: Want::ExportedFunction,
        }))
        .chain(self.assertions.iter().map(|&span| Ask {
            span,
            want: Want::Definition,
        }))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts, avoid_breaking_exported_api: bool) -> Option<Candidate> {
        if !facts.holds(self.returned, Want::ResultReturn)
            || !facts.holds(self.constructor, Want::StandardItem(StandardItem::ResultOk))
            || (avoid_breaking_exported_api && self.public_name.is_some_and(|span| {
                !matches!(facts.answer(span, Want::ExportedFunction), Some(Answer::Holds(false)))
            }))
            || !self.assertions.iter().all(|&span| {
                matches!(facts.definition(span), Some(Definition::Macro { origin: Origin::Builtin, path, .. })
                    if path.split_once("::").is_some_and(|(lib, rest)| {
                        matches!(lib, "core" | "std")
                            && rest.rsplit("::").next().is_some_and(|name| MACROS.contains(&name))
                    }))
            })
        {
            return None;
        }
        Some(Candidate {
            range: self.range,
            lint: &LINT,
            message: if facts.holds(self.payload, Want::Unit) {
                UNIT_MESSAGE
            } else {
                RESULT_MESSAGE
            },
        })
    }
}

const UNIT_MESSAGE: &str = "this function's return value is unnecessary";
const RESULT_MESSAGE: &str = "this function's return value is unnecessarily wrapped by `Result`";

#[cfg(test)]
#[path = "tests/unnecessary_wraps.rs"]
mod tests;
