//! Recognize Option branches and closures that preserve exactly one payload.
use crate::{maybe_flow_support as support, pattern_sites::holds};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, StandardItem, StandardVariant, Want, Type, Origin};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_filter",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

use crate::pattern_sites::{ask, tuple_field};

pub enum Edit {
    Machine(String),
    Review(String),
}

enum Form {
    Branch { receiver: String, braces: bool },
    Closure { prefix: String, comments: bool },
}

pub struct Site {
    pub range: TextRange,
    required: Vec<Ask>,
    input: Ask,
    copy: Ask,
    form: Form,
    parameter: String,
    predicate: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let expr = ast::Expr::cast(node.clone())?;
        if crate::constant_context::contains(node) {
            return None;
        }
        let mut required = Vec::new();
        let (range, input, binding, body, form) = if let ast::Expr::MethodCallExpr(call) = expr {
            let method = call.name_ref()?;
            if method.text() != "and_then" {
                return None;
            }
            let args = call.arg_list()?;
            let mut args = args.args();
            let ast::Expr::ClosureExpr(closure) = args.next()? else {
                return None;
            };
            let params = closure.param_list()?;
            let mut params = params.params();
            let ast::Pat::IdentPat(binding) = params.next()?.pat()? else {
                return None;
            };
            if args.next().is_some()
                || params.next().is_some()
                || binding.ref_token().is_some()
                || closure.async_token().is_some()
            {
                return None;
            }
            required.push(support::item(&call, StandardItem::OptionAndThen));
            let range = TextRange::new(
                method.syntax().text_range().start(),
                node.text_range().end(),
            );
            let comments = node.descendants_with_tokens().any(|t| {
                t.kind() == ra_ap_syntax::SyntaxKind::COMMENT
                    && range.contains_range(t.text_range())
            });
            let prefix = if closure.move_token().is_some() {
                "move "
            } else {
                ""
            };
            (
                range,
                call.receiver()?,
                binding,
                closure.body()?,
                Form::Closure {
                    prefix: prefix.into(),
                    comments,
                },
            )
        } else {
            let branch = support::Branch::lower(&expr)?;
            let (pat, depth) = support::peel_refs(branch.pattern)?;
            required.push(support::single_variant(
                &pat,
                "Some",
                StandardVariant::OptionSome,
            )?);
            required.extend(branch.fallback);
            required.push(support::unit_variant_ask(
                &support::plain_expr(branch.failure)?,
                "None",
            )?);
            let ast::Pat::TupleStructPat(tuple) = pat else {
                return None;
            };
            let ast::Pat::IdentPat(binding) = tuple_field(&tuple)? else {
                return None;
            };
            let mut input = branch.input;
            let mut refs = 0usize;
            while let ast::Expr::RefExpr(reference) = input {
                if reference.mut_token().is_some() {
                    return None;
                }
                input = reference.expr()?;
                refs = refs.checked_add(1)?;
            }
            if depth > refs {
                return None;
            }
            #[expect(
                clippy::wildcard_enum_match_arm,
                reason = "Unrecognized receivers need parentheses to preserve precedence"
            )]
            let mut receiver = match &input {
                ast::Expr::PathExpr(_)
                | ast::Expr::CallExpr(_)
                | ast::Expr::MethodCallExpr(_)
                | ast::Expr::FieldExpr(_)
                | ast::Expr::ParenExpr(_) => input.syntax().to_string(),
                _ => format!("({})", input.syntax()),
            };
            if depth < refs || binding.ref_token().is_some() {
                receiver.push_str(".as_ref()");
            }
            (
                branch.range,
                input,
                binding,
                branch.success,
                Form::Branch {
                    receiver,
                    braces: branch.braces,
                },
            )
        };
        if binding.pat().is_some() || binding.mut_token().is_some() {
            return None;
        }
        let parameter = binding.name()?.text().to_string();
        let needs_unsafe = body
            .syntax()
            .descendants()
            .filter_map(ast::BlockExpr::cast)
            .any(|b| b.unsafe_token().is_some());
        let ast::Expr::IfExpr(branch) = support::plain_expr(body)? else {
            return None;
        };
        let condition = branch.condition()?;
        if support::has_control_transfer(&condition) || matches!(condition, ast::Expr::LetExpr(_)) {
            return None;
        }
        let then = support::plain_expr(branch.then_branch()?.into())?;
        let ast::ElseBranch::Block(other) = branch.else_branch()? else {
            return None;
        };
        let other = support::plain_expr(other.into())?;
        let (some, none, invert) = if support::constructor_argument(&then, "Some").is_some() {
            (then, other, false)
        } else {
            (other, then, true)
        };
        let mapped = support::constructor_argument(&some, "Some")?;
        if !support::same_written_name(&mapped, &parameter) {
            return None;
        }
        required.push(support::constructor_ask(&some, "Some")?);
        required.push(support::unit_variant_ask(&none, "None")?);
        Some(Self {
            range,
            required,
            input: ask(&input, Want::Type),
            copy: ask(&input, Want::CopyValue),
            form,
            parameter,
            predicate: predicate(condition, needs_unsafe, invert)?,
        })
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.required.iter().copied().chain([self.input, self.copy])
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, Edit)> {
        if !self.required.iter().all(|q| holds(facts, *q))
            || !matches!(facts.type_of(self.input.span),Some(Type::Adt{origin:Origin::Builtin,path,..}) if path=="option::Option")
        {
            return None;
        }
        let Answer::Holds(copy) = facts.answer(self.copy.span, self.copy.want)? else {
            return None;
        };
        let amp = if *copy { "&" } else { "" };
        let closure = format!("|{amp}{}| {}", self.parameter, self.predicate);
        let edit = match &self.form {
            Form::Branch { receiver, braces } => {
                let call = format!("{receiver}.filter({closure})");
                Edit::Machine(if *braces {
                    format!("{{ {call} }}")
                } else {
                    call
                })
            },
            Form::Closure { prefix, comments } => {
                let call = format!("filter({prefix}{closure})");
                if *comments {
                    Edit::Review(call)
                } else {
                    Edit::Machine(call)
                }
            },
        };
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "manual implementation of `Option::filter`",
            },
            edit,
        ))
    }
}

fn predicate(condition: ast::Expr, needs_unsafe: bool, invert: bool) -> Option<String> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only strip the recognized condition wrapper"
    )]
    let condition = match condition {
        ast::Expr::BlockExpr(block) if block.stmt_list()?.statements().next().is_none() => {
            block.tail_expr()?
        },
        other => other,
    };
    let text = condition.syntax().to_string();
    if needs_unsafe {
        let prefix = if invert { "!" } else { "" };
        return Some(format!("{prefix}unsafe {{ {text} }}"));
    }
    if !invert {
        return Some(text);
    }
    if let ast::Expr::BinExpr(binary) = condition {
        let op = match binary.op_token()?.text() {
            "==" => "!=",
            "!=" => "==",
            "<" => ">=",
            ">" => "<=",
            "<=" => ">",
            ">=" => "<",
            _ => return Some(format!("!({text})")),
        };
        return Some(format!(
            "{} {op} {}",
            binary.lhs()?.syntax(),
            binary.rhs()?.syntax()
        ));
    }
    Some(format!("!{text}"))
}

#[cfg(test)]
#[path = "tests/manual_filter.rs"]
mod tests;
