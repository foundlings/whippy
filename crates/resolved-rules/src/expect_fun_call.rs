use crate::{ask, evaluation::Evaluation, extraction::ungroup};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, MacroOperand, Origin, Owner, Type, Want};
use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::expect_fun_call",
    groups: &["clippy::all", "clippy::perf", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    method: Ask,
    strings: Vec<Ask>,
    formats: Vec<Ask>,
    arguments: String,
}

impl Site {
    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        std::iter::once(self.method).chain(self.strings.iter().chain(&self.formats).copied())
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, String)> {
        let Definition::Method {
            owner:
                Owner::Inherent {
                    origin: Origin::Builtin,
                    path,
                },
            name,
        } = facts.definition(self.method.span)?
        else {
            return None;
        };
        let closure = match path.as_str() {
            "option::Option" => "||",
            "result::Result" => "|_|",
            _ => return None,
        };
        if name != "expect" || !self.formats.iter().all(|q| facts.holds(q.span, q.want)) {
            return None;
        }
        for q in &self.strings {
            let mut ty = facts.type_of(q.span)?;
            while let Type::Reference(inner) = ty {
                ty = inner;
            }
            if !matches!(ty, Type::Adt {origin:Origin::Builtin,path,..} if path=="string::String") {
                return None;
            }
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "function call inside of `expect`",
            },
            format!("unwrap_or_else({closure} panic!({}))", self.arguments),
        ))
    }
}

fn root(mut expr: ast::Expr, strings: &mut Vec<Ask>) -> Option<ast::Expr> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Stop peeling at the first ordinary value expression"
    )]
    loop {
        expr = match ungroup(expr)? {
            ast::Expr::BlockExpr(block)
                if block.const_token().is_none()
                    && block.async_token().is_none()
                    && block.stmt_list()?.statements().next().is_none() =>
            {
                block.tail_expr()?
            },
            ast::Expr::RefExpr(reference) => {
                let inner = ungroup(reference.expr()?)?;
                // Keep the borrow of a potentially unsized place.
                if matches!(
                    inner,
                    ast::Expr::IndexExpr(_) | ast::Expr::PrefixExpr(_) | ast::Expr::FieldExpr(_)
                ) {
                    return Some(reference.into());
                }
                inner
            },
            ast::Expr::MethodCallExpr(call)
                if matches!(call.name_ref()?.text(), "as_str" | "as_ref")
                    && call.arg_list()?.args().next().is_none() =>
            {
                let receiver = ungroup(call.receiver()?)?;
                if !matches!(receiver, ast::Expr::MacroExpr(_)) {
                    strings.push(ask(receiver.syntax().text_range(), Want::Type));
                }
                receiver
            },
            other => return Some(other),
        }
    }
}

fn inputs(expr: &ast::MacroExpr) -> Option<String> {
    let tree = expr.macro_call()?.token_tree()?;
    let mut tokens = tree
        .syntax()
        .children_with_tokens()
        .skip(1)
        .filter(|token| !token.kind().is_trivia())
        .collect::<Vec<_>>();
    tokens.pop()?;
    if tokens.last()?.kind() == ra_ap_syntax::SyntaxKind::COMMA {
        tokens.pop()?;
    }
    let start = tree.syntax().text_range().start();
    let range = TextRange::new(
        tokens.first()?.text_range().start().checked_sub(start)?,
        tokens.last()?.text_range().end().checked_sub(start)?,
    );
    Some(tree.syntax().text().slice(range).to_string())
}

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = call.name_ref()?;
    if method.text() != "expect" || Evaluation::of(call.syntax()) == Evaluation::Constant {
        return None;
    }
    let args = call.arg_list()?;
    let mut args = args.args();
    let mut strings = Vec::new();
    let message = root(args.next()?, &mut strings)?;
    if args.next().is_some() {
        return None;
    }
    let mut formats = Vec::new();
    let mut eager = false;
    for expr in message.syntax().descendants().filter_map(ast::Expr::cast) {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Other expressions need no special formatting treatment"
        )]
        match expr {
            ast::Expr::ReturnExpr(_) => return None,
            ast::Expr::CallExpr(_) | ast::Expr::MethodCallExpr(_)
                if Evaluation::of(expr.syntax()) == Evaluation::Runtime =>
            {
                eager = true
            },
            ast::Expr::MacroExpr(_) if Evaluation::of(expr.syntax()) == Evaluation::Runtime => {
                formats.push(ask(
                    expr.syntax().text_range(),
                    Want::MacroOperand(MacroOperand::StandardFormat),
                ))
            },
            _ => {},
        }
    }
    if !eager && formats.is_empty() {
        return None;
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only macros expose format arguments, other messages are formatted as values"
    )]
    let arguments = match message {
        ast::Expr::MacroExpr(m) => inputs(&m)?,
        other => format!("\"{{}}\", {}", other.syntax()),
    };
    Some(Site {
        range: TextRange::new(
            method.syntax().text_range().start(),
            call.syntax().text_range().end(),
        ),
        method: ask(call.syntax().text_range(), Want::Definition),
        strings,
        formats,
        arguments,
    })
}

#[cfg(test)]
#[path = "tests/expect_fun_call.rs"]
mod tests;
