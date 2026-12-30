//! Recognize direct identity branches with a standard default fallback.
use crate::{
    maybe_flow_support as support,
    pattern_sites::{ask, holds},
};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasGenericArgs},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Origin, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_unwrap_or_default",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    required: Vec<Ask>,
    fallback: Fallback,
    message: &'static str,
    pub edit: Option<Edit>,
}

pub enum Edit {
    Machine(String),
    Review(String),
    Unspecified(String),
}

enum Fallback {
    Literal,
    Collection(Ask),
    Integer(Ask, String),
}

impl Fallback {
    fn lower(expr: &ast::Expr) -> Option<Self> {
        if support::simple_default_literal(expr) {
            return Some(Self::Literal);
        }
        let ast::Expr::CallExpr(call) = expr else {
            return None;
        };
        if call.arg_list()?.args().next().is_some() {
            return None;
        }
        let ast::Expr::PathExpr(callee) = call.expr()? else {
            return None;
        };
        let path = callee.path()?;
        let name = path.segment()?.name_ref()?;
        let qualifier = path.qualifier()?.to_string();
        let ty = ask(expr, Want::Type);
        match (name.text(), qualifier.as_str()) {
            ("new" | "default", "Vec" | "String" | "std::vec::Vec" | "std::string::String") => {
                Some(Self::Collection(ty))
            },
            (
                "default",
                "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64"
                | "u128" | "usize",
            ) => Some(Self::Integer(ty, qualifier)),
            _ => None,
        }
    }
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if crate::constant_context::contains(node) {
            return None;
        }
        let expression = ast::Expr::cast(node.clone())?;
        let branch = support::Branch::lower(&expression)?;
        if branch.borrowed_fallback || branch.braces {
            return None;
        }
        let result = support::is_variant_name(&branch.pattern, "Ok");
        let (name, success) =
            support::unwrapped_binding(&branch.pattern, if result { "Ok" } else { "Some" })?;
        let value = support::plain_expr(branch.success)?;
        if !support::same_written_name(&value, &name) {
            return None;
        }
        let failure = support::plain_expr(branch.failure)?;
        let fallback = Fallback::lower(&failure)?;
        let mut required = vec![success];
        required.extend(branch.fallback);
        let matching = matches!(expression, ast::Expr::MatchExpr(_));
        // Keep the existing explicit Some/None diagnostics unchanged.
        if matching
            && !result
            && branch.fallback.is_some()
            && !matches!(fallback, Fallback::Integer(..))
        {
            return Some(Self {
                range: branch.range,
                required,
                fallback,
                message: "this pattern can be simplified with `Option::unwrap_or_default`",
                edit: None,
            });
        }
        let input = ask(&branch.input, Want::Type).span;
        required.extend([
            ask(&expression, Want::MovableFallbackInput(input)),
            ask(&value, Want::UnadjustedExpression),
            ask(&value, Want::SameType(ask(&failure, Want::Type).span)),
        ]);
        let receiver = if let Some(none) = support::unit_variant_ask(&branch.input, "None") {
            required.push(none);
            let Fallback::Integer(_, ty) = &fallback else {
                return None;
            };
            format!("{}::<{ty}>", branch.input)
        } else if matches!(
            branch.input,
            ast::Expr::PrefixExpr(_) | ast::Expr::CastExpr(_) | ast::Expr::BinExpr(_)
        ) {
            format!("({})", branch.input)
        } else {
            branch.input.to_string()
        };
        let text = format!("{receiver}.unwrap_or_default()");
        let inferred = branch
            .input
            .syntax()
            .descendants()
            .filter_map(ast::MethodCallExpr::cast)
            .any(|call| {
                call.name_ref().is_some_and(|name| name.text() == "parse")
                    && call.generic_arg_list().is_none()
            });
        let edit = if inferred {
            Edit::Unspecified(text)
        } else if node
            .descendants_with_tokens()
            .any(|t| t.kind() == ra_ap_syntax::SyntaxKind::COMMENT)
        {
            Edit::Review(text)
        } else {
            Edit::Machine(text)
        };
        let message = if matching {
            "match can be simplified with `.unwrap_or_default()`"
        } else {
            "if let can be simplified with `.unwrap_or_default()`"
        };
        Some(Self {
            range: branch.range,
            required,
            fallback,
            message,
            edit: Some(edit),
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.required.iter().copied().chain(match self.fallback {
            Fallback::Literal => None,
            Fallback::Integer(q, _) | Fallback::Collection(q) => Some(q),
        })
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !self.required.iter().all(|q| holds(facts, *q)) {
            return None;
        }
        let valid = match &self.fallback {
            Fallback::Literal => true,
            Fallback::Integer(q, expected) => {
                matches!(facts.type_of(q.span)?,Type::Integer(name) if name==expected)
            },
            Fallback::Collection(q) => {
                matches!(facts.type_of(q.span)?,Type::Adt{origin:Origin::Builtin,path,..} if matches!(path.as_str(),"vec::Vec"|"string::String"))
            },
        };
        valid.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: self.message,
        })
    }
}

#[cfg(test)]
#[path = "tests/manual_unwrap_or_default.rs"]
mod tests;
