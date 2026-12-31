//! Additional branch forms with a written place and independently resolved methods.
use super::{LINT, support, holds};
use crate::pattern_sites::{ask, span};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, SyntaxToken, ast,
    ast::{HasName, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub struct Checked {
    pub range: TextRange,
    pub question: Ask,
    name: String,
    guard: &'static str,
}

impl Checked {
    #[must_use]
    pub fn candidate(&self, facts: &Facts) -> Option<Candidate> {
        holds(facts, self.question).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "checked extraction",
        })
    }

    #[must_use]
    pub fn message(&self) -> String {
        format!(
            "called `unwrap` on `{}` after checking its variant with `{}`",
            self.name, self.guard
        )
    }

    pub fn branch(node: &SyntaxNode) -> Option<Self> {
        let branch = ast::IfExpr::cast(node.clone())?;
        let condition = support::plain_expr(branch.condition()?)?;
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only explicit presence tests establish the branch guard"
        )]
        let (test, block) = match condition {
            ast::Expr::MethodCallExpr(test)
                if matches!(test.name_ref()?.text(), "is_some" | "is_ok") =>
            {
                (test, branch.then_branch()?)
            },
            ast::Expr::BinExpr(or)
                if or.op_kind() == Some(ast::BinaryOp::LogicOp(ast::LogicOp::Or)) =>
            {
                let ast::Expr::MethodCallExpr(test) = or.lhs()? else {
                    return None;
                };
                let ast::ElseBranch::Block(block) = branch.else_branch()? else {
                    return None;
                };
                if test.name_ref()?.text() != "is_none" {
                    return None;
                }
                (test, block)
            },
            _ => return None,
        };
        let guard = match test.name_ref()?.text() {
            "is_some" => "is_some",
            "is_ok" => "is_ok",
            "is_none" => "is_none",
            _ => return None,
        };
        let receiver = test.receiver()?;
        let name = receiver.syntax().text().to_string();
        let body = block.stmt_list()?;
        let mut statements = body
            .statements()
            .map(|stmt| match stmt {
                ast::Stmt::ExprStmt(s) => s.expr(),
                ast::Stmt::Item(_) | ast::Stmt::LetStmt(_) => None,
            })
            .chain(body.tail_expr().map(Some));
        let first = statements.next()??;
        let (value, prior) = if let Some(last) = statements.next() {
            if statements.next().is_some() || !independent(first, &receiver)? {
                return None;
            }
            (last?, true)
        } else {
            (first, false)
        };
        if let ast::Expr::MacroExpr(m) = value {
            let call = m.macro_call()?;
            if prior
                || !matches!(
                    call.path()?.as_single_name_ref()?.text(),
                    "println" | "print" | "eprintln" | "eprint" | "format"
                )
            {
                return None;
            }
            let tokens = tokens(&call.token_tree()?);
            let [_, _, comma, ident, dot, method, left, right, _] = tokens.as_slice() else {
                return None;
            };
            if [
                comma.text(),
                ident.text(),
                dot.text(),
                method.text(),
                left.text(),
                right.text(),
            ] != [",", name.as_str(), ".", "unwrap", "(", ")"]
            {
                return None;
            }
            let range = ident.text_range().cover(right.text_range());
            return Some(Self {
                range,
                question: ask(&call, Want::GuardedMacroUnwrap(span(range))),
                name,
                guard,
            });
        }
        if guard == "is_none" {
            return None;
        }
        let value = if let ast::Expr::BinExpr(assign) = value {
            if !matches!(assign.lhs()?, ast::Expr::UnderscoreExpr(_))
                || assign.op_kind() != Some(ast::BinaryOp::Assignment { op: None })
            {
                return None;
            }
            assign.rhs()?
        } else if prior {
            value
        } else {
            return None;
        };
        let ast::Expr::MethodCallExpr(call) = value else {
            return None;
        };
        if call.name_ref()?.text() != "unwrap" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Unsupported receiver shapes cannot establish a place"
        )]
        let base = match call.receiver()? {
            ast::Expr::MethodCallExpr(view) if view.name_ref()?.text() == "as_ref" => {
                view.receiver()?
            },
            ast::Expr::FieldExpr(field) if prior => field.into(),
            _ => return None,
        };
        if base.syntax().text() != receiver.syntax().text() {
            return None;
        }
        Some(Self {
            range: call.syntax().text_range(),
            question: ask(&call, Want::BorrowedUnwrap),
            name,
            guard,
        })
    }
}

fn place(mut value: ast::Expr) -> Option<Vec<String>> {
    let mut fields = Vec::new();
    while let ast::Expr::FieldExpr(field) = value {
        fields.push(field.name_ref()?.text().trim_start_matches("r#").to_owned());
        value = field.expr()?;
    }
    let ast::Expr::PathExpr(root) = value else {
        return None;
    };
    fields.push(root.path()?.as_single_name_ref()?.text().to_owned());
    fields.reverse();
    Some(fields)
}

fn independent(statement: ast::Expr, receiver: &ast::Expr) -> Option<bool> {
    let path = place(receiver.clone())?;
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only recognized uses can prove the place remains guarded"
    )]
    match statement {
        ast::Expr::BinExpr(assign)
            if assign.op_kind() == Some(ast::BinaryOp::Assignment { op: None })
                && matches!(assign.rhs()?, ast::Expr::Literal(_)) =>
        {
            let written = place(assign.lhs()?)?;
            Some(
                written.first() == path.first()
                    && !written.starts_with(&path)
                    && !path.starts_with(&written),
            )
        },
        ast::Expr::CallExpr(call) if matches!(call.expr()?, ast::Expr::PathExpr(_)) => {
            let mut args = call.arg_list()?.args();
            let ast::Expr::RefExpr(reference) = args.next()? else {
                return None;
            };
            Some(
                reference.mut_token().is_none()
                    && args.next().is_none()
                    && path.starts_with(&place(reference.expr()?)?),
            )
        },
        _ => None,
    }
}

fn tokens(tree: &ast::TokenTree) -> Vec<SyntaxToken> {
    tree.syntax()
        .descendants_with_tokens()
        .filter_map(ra_ap_syntax::NodeOrToken::into_token)
        .filter(|t| !t.kind().is_trivia())
        .collect()
}

pub struct Template {
    name: String,
    range: TextRange,
    guard: &'static str,
}

impl Template {
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let definition = ast::MacroRules::cast(node.clone())?;
        let tokens = tokens(&definition.token_tree()?);

        for part in tokens.windows(14) {
            if part.first()?.text() != "if" {
                continue;
            }
            let mut parts = part.iter();
            parts.next()?;
            let dollar = parts.next()?;
            let id = parts.next()?;
            let dot = parts.next()?;
            let test = parts.next()?;
            if [dollar.text(), dot.text()] != ["$", "."] {
                continue;
            }
            let guard = match test.text() {
                "is_some" => "is_some",
                "is_ok" => "is_ok",
                _ => continue,
            };
            if !parts
                .by_ref()
                .take(3)
                .map(SyntaxToken::text)
                .eq(["(", ")", "{"])
            {
                continue;
            }
            let start = parts.next()?;
            if start.text() == "$"
                && parts
                    .map(SyntaxToken::text)
                    .eq([id.text(), ".", "unwrap", "(", ")"])
            {
                return Some(Self {
                    name: definition.name()?.text().to_owned(),
                    range: start.text_range().cover(part.last()?.text_range()),
                    guard,
                });
            }
        }
        None
    }

    #[must_use]
    pub fn invocation(&self, call: &ast::MacroCall) -> Option<Checked> {
        if call.path()?.as_single_name_ref()?.text() != self.name {
            return None;
        }
        let args = tokens(&call.token_tree()?);
        let [_, name, _] = args.as_slice() else {
            return None;
        };
        Some(Checked {
            range: self.range,
            question: ask(call, Want::GuardedMacroUnwrap(span(self.range))),
            name: name.text().to_owned(),
            guard: self.guard,
        })
    }
}
