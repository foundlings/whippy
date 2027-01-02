use ra_ap_syntax::ast::HasArgList as _;
use crate::{
    SourceEdit,
    option_transform::{Container, Proof},
};
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Origin, PointerCheck, StandardVariant, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::option_if_let_else",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    proof: crate::option_transform::Site,
    edit: Edit,
}

enum Edit {
    Direct(SourceEdit),
    Borrowed {
        option_type: Ask,
        mutability: Ask,
        shared: SourceEdit,
        mutable: SourceEdit,
    },
    Dereference {
        operand: Ask,
        raw: SourceEdit,
        other: SourceEdit,
    },
}

impl Site {
    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.proof.questions().chain(
            match &self.edit {
                Edit::Direct(_) => [None, None],
                Edit::Borrowed {
                    option_type,
                    mutability,
                    ..
                } => [Some(*option_type), Some(*mutability)],
                Edit::Dereference { operand, .. } => [Some(*operand), None],
            }
            .into_iter()
            .flatten(),
        )
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, &SourceEdit)> {
        let candidate = self.proof.check(facts)?;
        let edit = match &self.edit {
            Edit::Direct(edit) => edit,
            Edit::Borrowed {
                option_type,
                mutability,
                shared,
                mutable,
            } => {
                if !matches!(
                    facts.type_of(option_type.span),
                    Some(Type::Reference(inner))
                        if matches!(inner.as_ref(), Type::Adt {
                            origin: Origin::Builtin,
                            path,
                            ..
                        } if path == "option::Option")
                ) {
                    return None;
                }
                let Answer::Holds(is_mutable) = facts.answer(mutability.span, mutability.want)?
                else {
                    return None;
                };
                if *is_mutable { mutable } else { shared }
            },
            Edit::Dereference {
                operand,
                raw,
                other,
            } => {
                let Answer::Holds(is_raw) = facts.answer(operand.span, operand.want)? else {
                    return None;
                };
                if *is_raw { raw } else { other }
            },
        };
        Some((candidate, edit))
    }
}

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    if let Some(matching) = ast::MatchExpr::cast(node.clone()) {
        return lower_match(&matching);
    }
    let expression = ast::IfExpr::cast(node.clone())?;
    if expression
        .syntax()
        .parent()
        .and_then(ast::IfExpr::cast)
        .is_some_and(|parent| {
            matches!(parent.else_branch(), Some(ast::ElseBranch::IfExpr(nested)) if nested == expression)
        })
        || in_const_context(node)
    {
        return None;
    }
    let ast::Expr::LetExpr(condition) = expression.condition()? else {
        return None;
    };
    let pattern = condition.pat()?;
    if let Some(ok) = variant_binding(&pattern, "Ok") {
        let ast::ElseBranch::Block(other) = expression.else_branch()? else {
            return None;
        };
        let then = expression.then_branch()?.stmt_list()?;
        if then.statements().next().is_some() {
            return None;
        }
        return result_site(
            node,
            condition.expr()?,
            ok,
            then.tail_expr()?,
            lower_fallback(&other)?,
            None,
        );
    }
    let (binding, some) = option_variant_binding(&pattern)?;
    let written_scrutinee = condition.expr()?;
    let (scrutinee, borrow) = option_receiver(&written_scrutinee)?;
    if !matches!(scrutinee, ast::Expr::PathExpr(_) | ast::Expr::FieldExpr(_)) {
        return None;
    }
    let then_branch = expression.then_branch()?;
    let ast::ElseBranch::Block(else_branch) = expression.else_branch()? else {
        return None;
    };
    let then_value = lower_then(&then_branch, &binding.name)?;
    let list = else_branch.stmt_list()?;
    let fallback = list.tail_expr()?;
    let lazy_fallback = if list.statements().next().is_some() {
        if !matches!(scrutinee, ast::Expr::PathExpr(_))
            || !matches!(binding.mode, BindingMode::Value)
            || !matches!(borrow, OptionBorrow::None)
            || then_branch.stmt_list()?.statements().next().is_some()
            || !closed_expression(&then_value.value, std::slice::from_ref(&binding.name))
        {
            return None;
        }
        arithmetic_fallback_block(&list, &fallback)?;
        Some(format!("|| {}", else_branch.syntax().text()))
    } else if closed_expression(&fallback, &[]) {
        None
    } else {
        if !matches!(scrutinee, ast::Expr::PathExpr(_))
            || !matches!(binding.mode, BindingMode::Value)
            || !matches!(borrow, OptionBorrow::None)
            || then_value.closure_body != binding.name
        {
            return None;
        }
        Some(local_zero_arg_fallback(&expression, &fallback)?)
    };
    let adjustment = match binding.mode {
        BindingMode::Value => borrow,
        BindingMode::Ref => OptionBorrow::Shared,
        BindingMode::RefMut => OptionBorrow::Mutable,
        BindingMode::Mut => OptionBorrow::None,
    };
    let suffix = match adjustment {
        OptionBorrow::None => "",
        OptionBorrow::Shared => ".as_ref()",
        OptionBorrow::Mutable => ".as_mut()",
    };

    // The mutable reference returned by the arm can coerce to the shared
    // literal fallback. Require the binding itself and the same referent.
    let branch_types = if matches!(adjustment, OptionBorrow::Mutable)
        && matches!(&fallback, ast::Expr::RefExpr(reference) if reference.mut_token().is_none())
        && matches!(&then_value.value, ast::Expr::PathExpr(path) if path.syntax().text() == binding.name.as_str())
    {
        Proof::Holds(crate::ask(
            fallback.syntax().text_range(),
            whippy_evidence::Want::SameReferent(crate::span(
                then_value.value.syntax().text_range(),
            )),
        ))
    } else {
        Proof::same_option_types(&then_value.value, &fallback)
    };
    let edit_body = then_value.closure_body;
    let replace = |receiver: String| {
        let (method, fallback_text) = match &lazy_fallback {
            Some(name) => ("map_or_else", name.clone()),
            None => ("map_or", fallback.syntax().text().to_string()),
        };
        format!(
            "{receiver}{suffix}.{method}({}, |{}{}| {})",
            fallback_text,
            if binding.mode == BindingMode::Mut {
                "mut "
            } else {
                ""
            },
            binding.name,
            edit_body
        )
    };
    let option_type = if matches!(written_scrutinee, ast::Expr::PrefixExpr(_)) {
        &written_scrutinee
    } else {
        &scrutinee
    };
    let proof = crate::option_transform::Site::new(
        expression.syntax(),
        &LINT,
        if lazy_fallback.is_some() {
            "use Option::map_or_else instead of an if let/else"
        } else {
            "use Option::map_or instead of an if let/else"
        },
        [
            Proof::variant(some, StandardVariant::OptionSome),
            Proof::option_type(option_type),
            branch_types,
        ],
    );
    let range = proof.range;
    let other = SourceEdit {
        range,
        replacement: replace(scrutinee.syntax().text().to_string()),
    };
    let edit = if matches!(written_scrutinee, ast::Expr::PrefixExpr(_)) {
        Edit::Dereference {
            operand: crate::ask(
                scrutinee.syntax().text_range(),
                Want::PointerCheck(PointerCheck::RawPointerOperand),
            ),
            raw: SourceEdit {
                range,
                replacement: replace(format!("({})", written_scrutinee.syntax().text())),
            },
            other,
        }
    } else {
        Edit::Direct(other)
    };
    Some(Site { range, proof, edit })
}

struct ThenValue {
    value: ast::Expr,
    closure_body: String,
}

fn variant_binding<'a>(
    pattern: &'a ast::Pat,
    variant: &str,
) -> Option<(String, &'a ast::TupleStructPat)> {
    let ast::Pat::TupleStructPat(pattern) = pattern else {
        return None;
    };
    if pattern.path()?.segment()?.name_ref()?.text() != variant {
        return None;
    }
    let mut fields = pattern.fields();
    let name = simple_binding(fields.next()?)?;
    fields.next().is_none().then_some((name, pattern))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BindingMode {
    Value,
    Mut,
    Ref,
    RefMut,
}

struct OptionBinding {
    name: String,
    mode: BindingMode,
}

#[derive(Clone, Copy)]
enum OptionBorrow {
    None,
    Shared,
    Mutable,
}

fn option_variant_binding(pattern: &ast::Pat) -> Option<(OptionBinding, &ast::TupleStructPat)> {
    let ast::Pat::TupleStructPat(tuple) = pattern else {
        return None;
    };
    if tuple.path()?.segment()?.name_ref()?.text() != "Some" {
        return None;
    }
    let mut fields = tuple.fields();
    let ast::Pat::IdentPat(binding) = fields.next()? else {
        return None;
    };
    if binding.pat().is_some() || fields.next().is_some() {
        return None;
    }
    let mode = match (binding.ref_token().is_some(), binding.mut_token().is_some()) {
        (false, false) => BindingMode::Value,
        (false, true) => BindingMode::Mut,
        (true, false) => BindingMode::Ref,
        (true, true) => BindingMode::RefMut,
    };
    Some((
        OptionBinding {
            name: binding.name()?.text().to_owned(),
            mode,
        },
        tuple,
    ))
}

fn option_receiver(expression: &ast::Expr) -> Option<(ast::Expr, OptionBorrow)> {
    match expression {
        ast::Expr::RefExpr(reference) => Some((
            reference.expr()?,
            if reference.mut_token().is_some() {
                OptionBorrow::Mutable
            } else {
                OptionBorrow::Shared
            },
        )),
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref) => {
            Some((prefix.expr()?, OptionBorrow::None))
        },
        _ => Some((expression.clone(), OptionBorrow::None)),
    }
}

fn simple_binding(pattern: ast::Pat) -> Option<String> {
    let ast::Pat::IdentPat(binding) = pattern else {
        return None;
    };
    if binding.mut_token().is_some() || binding.ref_token().is_some() || binding.pat().is_some() {
        return None;
    }
    Some(binding.name()?.text().to_string())
}

// Only locals introduced by the pattern or by the closure body may be read.
// Reject qualified paths even when their final segment has the same spelling.
fn closed_expression(expr: &ast::Expr, locals: &[String]) -> bool {
    match expr {
        ast::Expr::Literal(_) => true,
        ast::Expr::PathExpr(value) => value.path().is_some_and(|path| {
            path.qualifier().is_none()
                && path.coloncolon_token().is_none()
                && path
                    .segment()
                    .and_then(|segment| segment.name_ref())
                    .is_some_and(|name| locals.iter().any(|local| name.text() == local.as_str()))
        }),
        ast::Expr::TupleExpr(tuple) => tuple
            .fields()
            .all(|value| closed_expression(&value, locals)),
        ast::Expr::ParenExpr(paren) => paren
            .expr()
            .is_some_and(|value| closed_expression(&value, locals)),
        ast::Expr::BinExpr(binary) => {
            !locals.is_empty()
                && match binary.op_kind() {
                    Some(ast::BinaryOp::ArithOp(_)) => {
                        binary
                            .lhs()
                            .is_some_and(|value| closed_expression(&value, locals))
                            && binary
                                .rhs()
                                .is_some_and(|value| closed_expression(&value, locals))
                    },
                    Some(ast::BinaryOp::Assignment { .. }) => {
                        binary
                            .lhs()
                            .is_some_and(|value| local_place(&value, locals))
                            && binary
                                .rhs()
                                .is_some_and(|value| closed_expression(&value, locals))
                    },
                    _ => false,
                }
        },
        ast::Expr::RefExpr(reference) => reference
            .expr()
            .is_some_and(|value| matches!(value, ast::Expr::Literal(_))),
        _ => false,
    }
}

fn local_place(expression: &ast::Expr, locals: &[String]) -> bool {
    match expression {
        ast::Expr::PathExpr(_) => closed_expression(expression, locals),
        ast::Expr::PrefixExpr(prefix) if prefix.op_kind() == Some(ast::UnaryOp::Deref) => prefix
            .expr()
            .is_some_and(|inner| closed_expression(&inner, locals)),
        _ => false,
    }
}

fn lower_then(block: &ast::BlockExpr, binding: &str) -> Option<ThenValue> {
    let list = block.stmt_list()?;
    let mut locals = vec![binding.to_owned()];
    let has_statements = list.statements().next().is_some();
    for statement in list.statements() {
        match statement {
            ast::Stmt::LetStmt(local) => {
                if local.let_else().is_some() || !closed_expression(&local.initializer()?, &locals)
                {
                    return None;
                }
                locals.push(simple_binding(local.pat()?)?);
            },
            ast::Stmt::ExprStmt(statement) => {
                let value = statement.expr()?;
                if !matches!(value, ast::Expr::BinExpr(_)) || !closed_expression(&value, &locals) {
                    return None;
                }
            },
            _ => return None,
        }
    }
    let value = list.tail_expr()?;
    if !(closed_expression(&value, &locals)
        || matches!(&value, ast::Expr::MethodCallExpr(_) if simple_match_value(&value, binding)))
    {
        return None;
    }
    // Clippy spaces the outer operator but preserves each operand's written
    // grouping. A multi-statement closure keeps its entire block.
    let closure_body = if has_statements {
        block.syntax().text().to_string()
    } else {
        let tail = crate::extraction::ungroup(value.clone())?;
        if let ast::Expr::BinExpr(binary) = tail {
            format!(
                "{} {} {}",
                binary.lhs()?.syntax().text(),
                binary.op_token()?.text(),
                binary.rhs()?.syntax().text(),
            )
        } else {
            tail.syntax().text().to_string()
        }
    };
    Some(ThenValue {
        value,
        closure_body,
    })
}

fn lower_fallback(block: &ast::BlockExpr) -> Option<ast::Expr> {
    let list = block.stmt_list()?;
    if list.statements().next().is_some() {
        return None;
    }
    let value = list.tail_expr()?;
    (closed_expression(&value, &[]) || vec_new_call(&value).is_some()).then_some(value)
}

fn arithmetic_fallback_block(list: &ast::StmtList, tail: &ast::Expr) -> Option<()> {
    let mut statements = list.statements();
    let ast::Stmt::LetStmt(local) = statements.next()? else {
        return None;
    };
    if local.let_else().is_some() {
        return None;
    }
    let ast::Pat::IdentPat(pattern) = local.pat()? else {
        return None;
    };
    if pattern.mut_token().is_none() || pattern.ref_token().is_some() || pattern.pat().is_some() {
        return None;
    }
    let name = pattern.name()?.text().to_string();
    let initial = local.initializer()?;
    if !matches!(&initial, ast::Expr::Literal(literal) if matches!(literal.kind(), ast::LiteralKind::IntNumber(_)))
    {
        return None;
    }
    let locals = std::slice::from_ref(&name);
    let mut statements = statements.peekable();
    statements.peek()?;
    for statement in statements {
        let ast::Stmt::ExprStmt(expression_statement) = statement else {
            return None;
        };
        let expression = expression_statement.expr()?;
        let ast::Expr::BinExpr(binary) = &expression else {
            return None;
        };
        if !matches!(binary.op_kind(), Some(ast::BinaryOp::Assignment { .. }))
            || !binary.lhs().is_some_and(|left| {
                local_place(&left, locals) && left.syntax().text() == name.as_str()
            })
            || !binary
                .rhs()
                .is_some_and(|right| closed_expression(&right, locals))
        {
            return None;
        }
    }
    (matches!(tail, ast::Expr::PathExpr(path) if path.syntax().text() == name.as_str()))
        .then_some(())
}

fn local_zero_arg_fallback(expression: &ast::IfExpr, fallback: &ast::Expr) -> Option<String> {
    let ast::Expr::CallExpr(call) = fallback else {
        return None;
    };
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let ast::Expr::PathExpr(callee) = call.expr()? else {
        return None;
    };
    let name = callee.path()?.as_single_name_ref()?.text().to_string();
    let start = expression.syntax().text_range().start();
    let list = expression
        .syntax()
        .ancestors()
        .find_map(ast::StmtList::cast)?;
    let local = list
        .statements()
        .filter_map(|statement| {
            let ast::Stmt::LetStmt(local) = statement else {
                return None;
            };
            (local.syntax().text_range().end() <= start && simple_binding(local.pat()?)? == name)
                .then_some(local)
        })
        .last()?;
    let ast::Expr::ClosureExpr(closure) = local.initializer()? else {
        return None;
    };
    closure
        .param_list()?
        .params()
        .next()
        .is_none()
        .then_some(name)
}

fn lower_match(matching: &ast::MatchExpr) -> Option<Site> {
    if in_const_context(matching.syntax()) {
        return None;
    }
    let scrutinee = matching.expr()?;
    if let ast::Expr::CallExpr(call) = &scrutinee {
        let ast::Expr::PathExpr(callee) = call.expr()? else {
            return None;
        };
        if callee.path()?.segment()?.name_ref()?.text() != "Some" {
            return None;
        }
    } else if !matches!(scrutinee, ast::Expr::PathExpr(_)) {
        return None;
    }
    let arms = matching.match_arm_list()?.arms().collect::<Vec<_>>();
    let [some_arm, none_arm] = arms.as_slice() else {
        return None;
    };
    if some_arm.guard().is_some() || none_arm.guard().is_some() {
        return None;
    }
    let first = some_arm.pat()?;
    let second = none_arm.pat()?;
    if let Some(ok) = variant_binding(&first, "Ok") {
        return result_site(
            matching.syntax(),
            scrutinee,
            ok,
            some_arm.expr()?,
            none_arm.expr()?,
            Some(&second),
        );
    }
    if let Some(ok) = variant_binding(&second, "Ok") {
        return result_site(
            matching.syntax(),
            scrutinee,
            ok,
            none_arm.expr()?,
            some_arm.expr()?,
            Some(&first),
        );
    }
    let (binding, some_pattern) = variant_binding(&first, "Some")?;
    if !none_pattern(none_arm.pat()?) {
        return None;
    }
    let some_value = some_arm.expr()?;
    let fallback = none_arm.expr()?;
    if let Some(call) = direct_binding_call(&some_value, &binding)
        && matches!(fallback, ast::Expr::Literal(_))
        && matches!(scrutinee, ast::Expr::PathExpr(_))
    {
        let option_type = crate::ask(scrutinee.syntax().text_range(), Want::Type);
        let mutability = crate::ask(
            scrutinee.syntax().text_range(),
            Want::PointerCheck(PointerCheck::MutableReferenceOperand),
        );
        let proof = crate::option_transform::Site::new(
            matching.syntax(),
            &LINT,
            "use Option::map_or instead of an if let/else",
            [
                Proof::Holds(crate::ask(
                    call.expr()?.syntax().text_range(),
                    Want::PointerCheck(PointerCheck::FunctionItemOperand),
                )),
                Proof::variant(some_pattern, StandardVariant::OptionSome),
                Proof::same_option_types(&some_value, &fallback),
            ],
        );
        let range = proof.range;
        let call_text = call.syntax().text().to_string();
        let shared = SourceEdit {
            range,
            replacement: format!(
                "{}.as_ref().map_or({}, |{}| {})",
                scrutinee.syntax().text(),
                fallback.syntax().text(),
                binding,
                call_text
            ),
        };
        let mutable = SourceEdit {
            range,
            replacement: format!(
                "{}.as_mut().map_or({}, |{}| {})",
                scrutinee.syntax().text(),
                fallback.syntax().text(),
                binding,
                call_text
            ),
        };
        return Some(Site {
            range,
            proof,
            edit: Edit::Borrowed {
                option_type,
                mutability,
                shared,
                mutable,
            },
        });
    }
    if !simple_match_value(&some_value, &binding) || !matches!(fallback, ast::Expr::Literal(_)) {
        return None;
    }
    let replacement = format!(
        "{}.map_or({}, |{}| {})",
        scrutinee.syntax().text(),
        fallback.syntax().text(),
        binding,
        some_value.syntax().text(),
    );
    let proof = crate::option_transform::Site::new(
        matching.syntax(),
        &LINT,
        "use Option::map_or instead of an if let/else",
        [
            Proof::variant(some_pattern, StandardVariant::OptionSome),
            Proof::option_type(&scrutinee),
            Proof::same_option_types(&some_value, &fallback),
        ],
    );
    let range = proof.range;
    Some(Site {
        range,
        proof,
        edit: Edit::Direct(SourceEdit { range, replacement }),
    })
}

fn direct_binding_call(value: &ast::Expr, binding: &str) -> Option<ast::CallExpr> {
    let ast::Expr::CallExpr(call) = value else {
        return None;
    };
    let ast::Expr::PathExpr(callee) = call.expr()? else {
        return None;
    };
    callee.path()?.as_single_name_ref()?;
    let mut arguments = call.arg_list()?.args();
    let argument = arguments.next()?;
    if arguments.next().is_some()
        || !matches!(&argument, ast::Expr::PathExpr(path)
            if path.path()?.as_single_name_ref()?.text() == binding)
    {
        return None;
    }
    Some(call.clone())
}

fn binding_method(value: &ast::Expr, binding: &str, method: &str) -> Option<ast::MethodCallExpr> {
    let ast::Expr::MethodCallExpr(call) = value else {
        return None;
    };
    if call.name_ref()?.text() != method
        || call.arg_list()?.args().next().is_some()
        || !matches!(call.receiver()?, ast::Expr::PathExpr(path)
            if path.path()?.as_single_name_ref()?.text() == binding)
    {
        return None;
    }
    Some(call.clone())
}

fn vec_new_call(value: &ast::Expr) -> Option<ast::CallExpr> {
    let ast::Expr::CallExpr(call) = value else {
        return None;
    };
    if call.arg_list()?.args().next().is_some() || call.expr()?.syntax().text() != "Vec::new" {
        return None;
    }
    Some(call.clone())
}

// The pinned review suggestion replaces the whole match, including leading notes.
fn leading_notes_only(node: &SyntaxNode) -> Option<bool> {
    use ra_ap_syntax::SyntaxKind;
    let arms = ast::MatchExpr::cast(node.clone())?.match_arm_list()?;
    let before = arms.arms().next()?.pat()?.syntax().text_range().start();
    for comment in node
        .descendants_with_tokens()
        .filter(|t| t.kind() == SyntaxKind::COMMENT)
    {
        let token = comment.into_token()?;
        let previous = token.prev_token()?;
        if token.text_range().start() < arms.syntax().text_range().start()
            || token.text_range().end() > before
            || !token.text().starts_with("//")
            || token.text().starts_with("///")
            || token.text().starts_with("//!")
            || previous.kind() != SyntaxKind::WHITESPACE
            || !previous.text().contains('\n')
        {
            return Some(false);
        }
    }
    Some(true)
}

fn result_site(
    node: &SyntaxNode,
    scrutinee: ast::Expr,
    (binding, ok): (String, &ast::TupleStructPat),
    value: ast::Expr,
    fallback: ast::Expr,
    rejected: Option<&ast::Pat>,
) -> Option<Site> {
    if !matches!(scrutinee, ast::Expr::PathExpr(_)) {
        return None;
    }
    let error = match rejected {
        None | Some(ast::Pat::WildcardPat(_)) => None,
        Some(ast::Pat::TupleStructPat(err))
            if err.path()?.segment()?.name_ref()?.text() == "Err" =>
        {
            let mut fields = err.fields();
            if !matches!(fields.next()?, ast::Pat::WildcardPat(_)) || fields.next().is_some() {
                return None;
            }
            Some(Proof::variant(err, StandardVariant::ResultErr))
        },
        _ => return None,
    };
    if let Some(call) = binding_method(&value, &binding, "clone") {
        let ast::Expr::CallExpr(empty) = &fallback else {
            return None;
        };
        if empty.expr()?.syntax().text() != "String::new"
            || empty.arg_list()?.args().next().is_some()
            || !leading_notes_only(node)?
        {
            return None;
        }
        let proof = crate::option_transform::Site::new(
            node,
            &LINT,
            "use Option::map_or_else instead of an if let/else",
            [
                Proof::variant(ok, StandardVariant::ResultOk),
                error?,
                Proof::unadjusted(&scrutinee, Container::Result),
                Proof::same_option_types(&value, &fallback),
                Proof::item(&call, whippy_evidence::StandardItem::CloneMethod),
                Proof::item(empty, whippy_evidence::StandardItem::StringNew),
                Proof::Holds(crate::ask(
                    call.receiver()?.syntax().text_range(),
                    Want::StringFact(whippy_evidence::StringFact::OwnedString),
                )),
            ],
        );
        let range = proof.range;
        let replacement = format!(
            "{}.map_or_else(|_| String::new(), |{}| {})",
            scrutinee.syntax().text(),
            binding,
            value.syntax().text(),
        );
        return Some(Site {
            range,
            proof,
            edit: Edit::Direct(SourceEdit { range, replacement }),
        });
    }
    if let Some(call) = binding_method(&value, &binding, "to_owned") {
        let vec_new = vec_new_call(&fallback)?;
        let proof = crate::option_transform::Site::new(
            node,
            &LINT,
            "use Option::map_or_else instead of an if let/else",
            [
                Proof::variant(ok, StandardVariant::ResultOk),
                Proof::unadjusted(&scrutinee, Container::Result),
                Proof::same_option_types(&value, &fallback),
                Proof::item(&call, whippy_evidence::StandardItem::ToOwned),
                Proof::item(&vec_new, whippy_evidence::StandardItem::VecNew),
                Proof::Holds(crate::ask(
                    call.receiver()?.syntax().text_range(),
                    Want::SharedSlice,
                )),
                Proof::ByteVector(crate::ask(call.syntax().text_range(), Want::Type)),
            ]
            .into_iter()
            .chain(error),
        );
        let range = proof.range;
        let replacement = format!(
            "{}.map_or_else(|_| Vec::new(), |{}| {})",
            scrutinee.syntax().text(),
            binding,
            value.syntax().text(),
        );
        return Some(Site {
            range,
            proof,
            edit: Edit::Direct(SourceEdit { range, replacement }),
        });
    }
    let ast::Expr::BinExpr(binary) = &value else {
        return None;
    };
    let ast::Expr::PathExpr(left) = binary.lhs()? else {
        return None;
    };
    let ast::Expr::Literal(right) = binary.rhs()? else {
        return None;
    };
    let ast::Expr::Literal(default) = &fallback else {
        return None;
    };
    if left.path()?.as_single_name_ref()?.text() != binding
        || !matches!(binary.op_kind(), Some(ast::BinaryOp::ArithOp(_)))
        || !matches!(right.kind(), ast::LiteralKind::IntNumber(_))
        || !matches!(default.kind(), ast::LiteralKind::IntNumber(_))
    {
        return None;
    }
    let proof = crate::option_transform::Site::new(
        node,
        &LINT,
        "use Option::map_or instead of an if let/else",
        [
            Proof::variant(ok, StandardVariant::ResultOk),
            Proof::unadjusted(&scrutinee, Container::Result),
            Proof::same_option_types(&value, &fallback),
        ]
        .into_iter()
        .chain(error),
    );
    let range = proof.range;
    let replacement = format!(
        "{}.map_or({}, |{}| {})",
        scrutinee.syntax().text(),
        fallback.syntax().text(),
        binding,
        value.syntax().text()
    );
    Some(Site {
        range,
        proof,
        edit: Edit::Direct(SourceEdit { range, replacement }),
    })
}

fn none_pattern(pattern: ast::Pat) -> bool {
    if let ast::Pat::IdentPat(binding) = &pattern {
        return binding.name().is_some_and(|name| name.text() == "None")
            && binding.pat().is_none()
            && binding.ref_token().is_none()
            && binding.mut_token().is_none();
    }
    let ast::Pat::PathPat(path) = pattern else {
        return false;
    };
    path.path()
        .and_then(|path| path.segment())
        .and_then(|segment| segment.name_ref())
        .is_some_and(|name| name.text() == "None")
}

fn simple_match_value(expression: &ast::Expr, binding: &str) -> bool {
    match expression {
        ast::Expr::PathExpr(path) => path
            .path()
            .and_then(|path| path.segment())
            .and_then(|segment| segment.name_ref())
            .is_some_and(|name| name.text() == binding),
        ast::Expr::BinExpr(binary) => {
            binary
                .lhs()
                .is_some_and(|left| simple_match_value(&left, binding))
                && binary
                    .rhs()
                    .is_some_and(|right| matches!(right, ast::Expr::Literal(_)))
                && matches!(binary.op_kind(), Some(ast::BinaryOp::ArithOp(_)))
        },
        ast::Expr::MethodCallExpr(call) => {
            call.name_ref().is_some_and(|name| name.text() == "len")
                && call
                    .receiver()
                    .is_some_and(|receiver| simple_match_value(&receiver, binding))
                && call
                    .arg_list()
                    .is_some_and(|args| args.args().next().is_none())
        },
        _ => false,
    }
}

fn in_const_context(node: &SyntaxNode) -> bool {
    node.ancestors().any(|ancestor| {
        ast::Fn::cast(ancestor.clone()).is_some_and(|function| function.const_token().is_some())
            || ast::BlockExpr::cast(ancestor.clone())
                .is_some_and(|block| block.const_token().is_some())
            || ancestor.kind() == ra_ap_syntax::SyntaxKind::CONST
            || ancestor.kind() == ra_ap_syntax::SyntaxKind::STATIC
    })
}

#[cfg(test)]
#[path = "tests/option_if_let_else.rs"]
mod tests;
