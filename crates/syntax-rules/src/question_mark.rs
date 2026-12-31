//! Recognize direct Option and Result control flow that can use `?`.
use crate::{
    maybe_flow_support as support,
    pattern_sites::{holds, ask},
};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Origin, StandardItem, StandardVariant, Type, Want};

pub use crate::manual_let_else::QUESTION_MARK as LINT;

/// The restriction level can suppress advice to introduce the operator.
pub static QUESTION_MARK_USED: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::question_mark_used",
    groups: &["clippy::restriction"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    checks: Vec<Ask>,
    input_type: Option<Ask>,
    form: Form,
}

enum Form {
    LetElse(Option<String>),
    Match(Option<String>),
    Block(Option<String>),
}

pub enum Edit<'a> {
    Review(&'a str),
    Machine(&'a str),
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if crate::constant_context::contains(node)
            || !crate::msrv::supports_at(node, (1, 13))
            || try_context(node) == TryContext::Inside
        {
            return None;
        }
        if let Some(local) = ast::LetStmt::cast(node.clone())
            && let Some(else_branch) = local.let_else()
        {
            let block = else_branch.block_expr()?;
            if block
                .syntax()
                .descendants_with_tokens()
                .any(|element| element.kind() == ra_ap_syntax::SyntaxKind::COMMENT)
                || block
                    .syntax()
                    .descendants()
                    .any(|node| crate::conditional(&node))
            {
                return None;
            }
            let initializer = local.initializer()?;
            let (option_pattern, binding_pattern, borrowed_edit) =
                some_payload(local.pat()?, &initializer)?;
            let list = block.stmt_list()?;
            let returned = if list.statements().next().is_none() {
                return_value(list.tail_expr()?)?
            } else if list.tail_expr().is_none() {
                return_value(ast::Expr::BlockExpr(block))?
            } else {
                return None;
            };
            let none = support::unit_variant_ask(&returned, "None")?;
            return Some(Self {
                form: Form::LetElse(borrowed_edit),
                range: crate::pattern_sites::local_range(&local)?,
                checks: vec![option_pattern, binding_pattern, none],
                input_type: Some(crate::pattern_sites::ask(&initializer, Want::Type)),
            });
        }
        if let Some(matching) = ast::MatchExpr::cast(node.clone()) {
            return Self::direct_match(&matching);
        }
        let branch = ast::IfExpr::cast(node.clone())?;
        let condition = support::plain_expr(branch.condition()?)?;
        if let ast::Expr::LetExpr(condition) = condition {
            return Self::if_let_option(&branch, &condition)
                .or_else(|| Self::if_let_result(&branch, &condition));
        }
        let ast::Expr::MethodCallExpr(call) = condition else {
            return None;
        };
        let receiver = call.receiver()?;
        if call.arg_list()?.args().next().is_some() {
            return None;
        }
        let returned = direct_return(branch.then_branch()?)?;
        let mut checks = Vec::new();
        let edit = match call.name_ref()?.text() {
            "is_none" => {
                checks.push(support::item(&call, StandardItem::OptionIsNone));
                checks.push(support::unit_variant_ask(&returned, "None")?);
                match branch.else_branch() {
                    Some(ast::ElseBranch::Block(other)) => {
                        let value = support::plain_expr(other.into())?;
                        if !matches!(receiver, ast::Expr::PathExpr(_) | ast::Expr::FieldExpr(_))
                            || receiver.syntax().text() != value.syntax().text()
                        {
                            return None;
                        }
                        Some(format!("Some({receiver}?)"))
                    },
                    Some(ast::ElseBranch::IfExpr(_)) => return None,
                    None if try_context(node) == TryContext::NestedBody => {
                        checks.push(ask(&receiver, Want::CopyValue));
                        Some(format!("{receiver}?;"))
                    },
                    None => None,
                }
            },
            "is_err" if branch.else_branch().is_none() => {
                checks.push(support::item(&call, StandardItem::ResultIsErr));
                checks.push(same_local(&receiver, &returned));
                checks.push(ask(&receiver, Want::CopyValue));
                Some(format!("{receiver}?;"))
            },
            _ => return None,
        };
        Some(Self {
            range: branch.syntax().text_range(),
            checks,
            input_type: None,
            form: Form::Block(edit),
        })
    }

    fn direct_match(matching: &ast::MatchExpr) -> Option<Self> {
        if matching
            .syntax()
            .descendants()
            .any(|node| crate::conditional(&node))
            || matching
                .syntax()
                .ancestors()
                .filter_map(ast::ClosureExpr::cast)
                .any(|closure| inferred_closure_output(&closure))
        {
            return None;
        }
        let (first, second) = support::two_arms(matching)?;
        let first_pattern = crate::pattern_sites::unparenthesized(first.pat()?)?;
        let (success, failure) = if ["None", "Err"]
            .into_iter()
            .any(|variant| support::is_variant_name(&first_pattern, variant))
        {
            (second, first)
        } else {
            (first, second)
        };
        let success_pattern = crate::pattern_sites::unparenthesized(success.pat()?)?;
        let failure_pattern = crate::pattern_sites::unparenthesized(failure.pat()?)?;
        let body = success.expr()?;
        let failure_value = crate::tail_position::unparenthesized(failure.expr()?)?;
        let returned = if let ast::Expr::BlockExpr(block) = failure_value {
            direct_return(block)?
        } else {
            return_value(failure_value)?
        };

        let input = matching.expr()?;
        let binding = payload(&success_pattern)?;
        let mut checks = vec![ask(&binding, Want::IrrefutableBindingPattern)];
        let mut direct_edit = matches!(input, ast::Expr::MacroExpr(_));
        if support::is_variant_name(&failure_pattern, "None") {
            checks.extend([
                support::variant(&success_pattern, StandardVariant::OptionSome),
                support::variant(&failure_pattern, StandardVariant::OptionNone),
                support::unit_variant_ask(&returned, "None")?,
            ]);
        } else {
            let argument = support::constructor_argument(&returned, "Err")?;
            #[expect(
                clippy::wildcard_enum_match_arm,
                reason = "Other argument forms do not prove forwarding"
            )]
            let forwarded = match &argument {
                ast::Expr::MethodCallExpr(call) if call.arg_list()?.args().next().is_none() => {
                    Some(call.receiver()?)
                },
                ast::Expr::CallExpr(call) if call.arg_list()?.args().count() == 1 => {
                    Some(call.arg_list()?.args().next()?)
                },
                _ => None,
            };
            let error = if let Some(inner) = forwarded {
                checks.push(support::item(&argument, StandardItem::Into));
                direct_edit = true;
                inner
            } else {
                argument
            };
            checks.extend([
                support::variant(&success_pattern, StandardVariant::ResultOk),
                support::variant(&failure_pattern, StandardVariant::ResultErr),
                direct_match_binding(&failure_pattern, error)?,
                support::constructor_ask(&returned, "Err")?,
            ]);
        }
        let edit = if identity(&binding, &body) {
            direct_edit.then(|| format!("{input}?"))
        } else {
            Some(extract_block(
                matching.syntax(),
                &binding,
                &input,
                &body,
                true,
            ))
        };
        Some(Self {
            range: support::match_range(matching)?,
            checks,
            input_type: None,
            form: Form::Match(edit),
        })
    }

    fn if_let_option(branch: &ast::IfExpr, condition: &ast::LetExpr) -> Option<Self> {
        let pattern = condition.pat()?;
        if !support::is_variant_name(&pattern, "Some") {
            return None;
        }
        let ast::ElseBranch::Block(failure) = branch.else_branch()? else {
            return None;
        };
        let returned = direct_return(failure)?;
        let body = ast::Expr::BlockExpr(branch.then_branch()?);
        let binding = payload(&pattern)?;
        let input = condition.expr()?;
        let edit = (!identity(&binding, &body))
            .then(|| extract_block(branch.syntax(), &binding, &input, &body, false));
        Some(Self {
            range: branch.syntax().text_range(),
            checks: vec![
                support::variant(&pattern, StandardVariant::OptionSome),
                support::unit_variant_ask(&returned, "None")?,
                crate::pattern_sites::ask(branch, Want::OptionIfLetExtraction),
            ],
            input_type: None,
            form: Form::Block(edit),
        })
    }

    fn if_let_result(branch: &ast::IfExpr, condition: &ast::LetExpr) -> Option<Self> {
        if let Some(other) = branch.else_branch() {
            let ast::ElseBranch::Block(failure) = other else {
                return None;
            };
            let pattern = condition.pat()?;
            let input = condition.expr()?;
            let returned = direct_return(failure)?;
            let value = support::plain_expr(branch.then_branch()?.into())?;
            let checks = vec![
                support::single_variant(&pattern, "Ok", StandardVariant::ResultOk)?,
                direct_match_binding(&pattern, value)?,
                same_local(&input, &returned),
                ask(
                    branch,
                    Want::MovableFallbackInput(ask(&input, Want::Type).span),
                ),
            ];
            let semi = if branch
                .syntax()
                .parent()
                .is_some_and(|parent| ast::ExprStmt::can_cast(parent.kind()))
            {
                ";"
            } else {
                ""
            };
            return Some(Self {
                range: branch.syntax().text_range(),
                checks,
                input_type: None,
                form: Form::Block(Some(format!("{input}?{semi}"))),
            });
        }
        let pattern =
            support::single_variant(&condition.pat()?, "Err", StandardVariant::ResultErr)?;
        let returned = direct_return(branch.then_branch()?)?;
        Some(Self {
            range: branch.syntax().text_range(),
            checks: vec![
                pattern,
                support::constructor_ask(&returned, "Err")?,
                crate::pattern_sites::ask(branch, Want::ResultIfLetPropagation),
            ],
            input_type: None,
            form: Form::Block(None),
        })
    }

    #[must_use]
    pub fn edit(&self) -> Option<Edit<'_>> {
        match &self.form {
            Form::LetElse(text) => text.as_deref().map(Edit::Review),
            Form::Match(text) | Form::Block(text) => text.as_deref().map(Edit::Machine),
        }
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.checks.iter().copied().chain(self.input_type)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if !self.checks.iter().copied().all(|ask| holds(facts, ask))
            || self.input_type.is_some_and(|ask| {
                !matches!(
                    facts.answer(ask.span, ask.want),
                    Some(Answer::Type(Type::Adt {
                        origin: Origin::Builtin,
                        path,
                        ..
                    })) if path == "option::Option"
                )
            })
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: match self.form {
                Form::LetElse(_) => "this `let...else` may be rewritten with the `?` operator",
                Form::Match(_) => "this `match` expression can be replaced with `?`",
                Form::Block(_) => "this block may be rewritten with the `?` operator",
            },
        })
    }
}

fn inferred_closure_output(closure: &ast::ClosureExpr) -> bool {
    // The conversion performed by `?` can leave an inferred error type unconstrained.
    closure
        .ret_type()
        .and_then(|output| output.ty())
        .is_none_or(|ty| {
            ty.syntax()
                .descendants()
                .any(|node| ast::InferType::can_cast(node.kind()))
        })
}

fn direct_match_binding(pattern: &ast::Pat, value: ast::Expr) -> Option<Ask> {
    let ast::Pat::TupleStructPat(tuple) = pattern else {
        return None;
    };
    let field = crate::pattern_sites::unparenthesized(crate::pattern_sites::tuple_field(tuple)?)?;
    let ast::Pat::IdentPat(binding) = &field else {
        return None;
    };
    let ast::Expr::PathExpr(value) = crate::tail_position::unparenthesized(value)? else {
        return None;
    };
    if binding.pat().is_some()
        || value.path()?.as_single_name_ref()?.text() != binding.name()?.text()
    {
        return None;
    }
    Some(crate::pattern_sites::ask(
        &field,
        Want::IrrefutableBindingPattern,
    ))
}

fn some_payload(pattern: ast::Pat, initializer: &ast::Expr) -> Option<(Ask, Ask, Option<String>)> {
    let pattern = crate::pattern_sites::unparenthesized(pattern)?;
    let ast::Pat::TupleStructPat(tuple) = &pattern else {
        return None;
    };
    let mut fields = tuple.fields();
    let payload = fields.next()?;
    if !support::is_variant_name(&pattern, "Some") || fields.next().is_some() {
        return None;
    }
    let borrowed_edit = if let ast::Pat::IdentPat(binding) = &payload
        && binding.ref_token().is_some()
    {
        let (method, prefix) = if binding.mut_token().is_some() {
            ("as_mut", "&mut ")
        } else {
            ("as_ref", "&")
        };
        let name = binding.name()?;
        let suffix = match binding.pat() {
            Some(ast::Pat::IdentPat(inner))
                if inner.ref_token().is_some() && inner.pat().is_none() =>
            {
                format!(" @ {}", inner.name()?)
            },
            Some(inner) => format!(" @ {prefix}{inner}"),
            None => String::new(),
        };
        let receiver = if matches!(
            initializer,
            ast::Expr::PathExpr(_) | ast::Expr::FieldExpr(_)
        ) {
            initializer.to_string()
        } else {
            format!("({initializer})")
        };
        Some(format!("let {name}{suffix} = {receiver}.{method}()?;"))
    } else {
        if !crate::manual_let_else::irrefutable_syntax(&payload)
            || payload
                .syntax()
                .descendants()
                .filter_map(ast::IdentPat::cast)
                .any(|binding| binding.ref_token().is_some())
        {
            return None;
        }
        None
    };
    Some((
        support::variant(&pattern, StandardVariant::OptionSome),
        crate::pattern_sites::ask(&payload, Want::IrrefutableBindingPattern),
        borrowed_edit,
    ))
}

#[derive(PartialEq, Eq)]
enum TryContext {
    Outside,
    Inside,
    NestedBody,
}

fn try_context(node: &SyntaxNode) -> TryContext {
    let mut boundary = false;
    for parent in node.ancestors().skip(1) {
        if ast::Fn::can_cast(parent.kind()) || ast::ClosureExpr::can_cast(parent.kind()) {
            boundary = true;
        }
        if ast::BlockExpr::cast(parent).is_some_and(|block| block.try_block_modifier().is_some()) {
            return if boundary {
                TryContext::NestedBody
            } else {
                TryContext::Inside
            };
        }
    }
    TryContext::Outside
}

fn same_local(first: &ast::Expr, second: &ast::Expr) -> Ask {
    ask(second, Want::SameLocal(ask(first, Want::Type).span))
}

fn payload(pattern: &ast::Pat) -> Option<ast::IdentPat> {
    let ast::Pat::TupleStructPat(tuple) = pattern else {
        return None;
    };
    let ast::Pat::IdentPat(binding) =
        crate::pattern_sites::unparenthesized(crate::pattern_sites::tuple_field(tuple)?)?
    else {
        return None;
    };
    binding.pat().is_none().then_some(binding)
}

fn identity(binding: &ast::IdentPat, body: &ast::Expr) -> bool {
    binding.name().is_some_and(|name| {
        support::plain_expr(body.clone())
            .is_some_and(|value| support::same_written_name(&value, name.text()))
    })
}

fn extract_block(
    node: &SyntaxNode,
    binding: &ast::IdentPat,
    input: &ast::Expr,
    body: &ast::Expr,
    reindent: bool,
) -> String {
    let indent = support::indentation(node);
    let text = body.to_string();
    let text = if reindent {
        support::reindent(&indent, &text)
    } else {
        text
    };
    let statement = format!("{indent}    let {binding} = {input}?;");
    if let Some(rest) = text.strip_prefix('{') {
        format!("{{\n{statement}{rest}")
    } else {
        format!("{{\n{statement}\n{indent}    {text}\n{indent}}}")
    }
}

fn direct_return(block: ast::BlockExpr) -> Option<ast::Expr> {
    if block
        .syntax()
        .descendants()
        .any(|node| crate::conditional(&node))
    {
        return None;
    }
    let list = block.stmt_list()?;
    if list.statements().next().is_none() {
        return_value(list.tail_expr()?)
    } else if list.tail_expr().is_none() {
        return_value(ast::Expr::BlockExpr(block))
    } else {
        None
    }
}

fn return_value(expression: ast::Expr) -> Option<ast::Expr> {
    let expression = crate::tail_position::unparenthesized(expression)?;
    if let ast::Expr::ReturnExpr(returning) = expression {
        return support::plain_expr(returning.expr()?);
    }
    let ast::Expr::BlockExpr(block) = expression else {
        return None;
    };
    let statements: Vec<_> = block.stmt_list()?.statements().collect();
    let [ast::Stmt::ExprStmt(statement)] = statements.as_slice() else {
        return None;
    };
    let ast::Expr::ReturnExpr(returning) = statement.expr()? else {
        return None;
    };
    support::plain_expr(returning.expr()?)
}

#[cfg(test)]
#[path = "tests/question_mark.rs"]
mod tests;
