//! Semantic questions for an argument with an exact source mapping through standard macros.
use ra_ap_hir::{
    AssocItem, BuiltinType, CallableKind, Impl, LangItem, ModuleDef, PathResolution, Semantics,
    Trait, Type,
};
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, AstToken, Edition, SourceFile, TextRange, ast};
use whippy_evidence::{Answer, FormatCapture, MacroOperand, Reason, Span};

type Sema<'db> = Semantics<'db, RootDatabase>;

pub(crate) fn builtin_macro(sema: &Sema<'_>, call: &ast::MacroCall) -> Option<ra_ap_hir::Macro> {
    let item = sema.resolve_macro_call(call)?;
    if crate::macro_scope::visible(sema, call, item)? != item {
        return None;
    }
    let krate = item.module(sema.db).krate(sema.db);
    (krate.is_builtin(sema.db) && !item.is_proc_macro()).then_some(item)
}

fn enclosing(source: &SourceFile, range: TextRange) -> Option<ast::MacroCall> {
    if !source.syntax().text_range().contains_range(range) {
        return None;
    }
    source
        .syntax()
        .covering_element(range)
        .ancestors()
        .find_map(ast::MacroCall::cast)
}

fn find<T>(
    sema: &Sema<'_>,
    call: &ast::MacroCall,
    range: TextRange,
    depth: u8,
    read: &impl Fn(ast::Expr) -> Option<T>,
) -> Option<T> {
    let depth = depth.checked_sub(1)?;
    builtin_macro(sema, call)?;
    let origin = sema.original_range(call.syntax()).file_id;
    let root = sema.expand_macro_call(call)?.value;
    for expression in root.descendants().filter_map(ast::Expr::cast) {
        if sema
            .original_range_opt(expression.syntax())
            .is_some_and(|mapped| mapped.file_id == origin && mapped.range == range)
            && let Some(answer) = read(expression.clone())
        {
            return Some(answer);
        }
        if let ast::Expr::MacroExpr(expression) = expression
            && let Some(nested) = expression.macro_call()
            && sema
                .original_range_opt(nested.syntax())
                .is_none_or(|mapped| mapped.file_id != origin || mapped.range.contains_range(range))
            && let Some(answer) = find(sema, &nested, range, depth, read)
        {
            return Some(answer);
        }
    }
    None
}

pub(crate) fn written_operand<T>(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    read: impl Fn(ast::Expr) -> Option<T>,
) -> Option<T> {
    if let Some(expression) = crate::answer::node::<ast::Expr>(source, span) {
        return read(expression);
    }
    let range = TextRange::new(span.start.into(), span.end.into());
    find(sema, &enclosing(source, range)?, range, 5, &read)
}

fn marked_wrapper(sema: &Sema<'_>, call: &ast::MacroCall) -> Option<ast::MacroRules> {
    use ra_ap_hir::HirFileId;
    use ra_ap_syntax::ast::HasAttrs;

    let item = sema.resolve_macro_call(call)?;
    let HirFileId::FileId(file) = sema.hir_file_for(call.syntax()) else {
        return None;
    };
    let definition = crate::macro_scope::local(sema, item, file.file_id(sema.db))?;
    definition
        .attrs()
        .any(|attr| {
            attr.syntax()
                .text()
                .to_string()
                .chars()
                .filter(|character| !character.is_whitespace())
                .collect::<String>()
                == "#[clippy::format_args]"
        })
        .then_some(definition)
}

fn forwarded_println(sema: &Sema<'_>, call: &ast::MacroCall) -> Option<ast::MacroCall> {
    let item = sema.resolve_macro_call(call)?;
    marked_wrapper(sema, call)?;
    crate::macro_scope::local(
        sema,
        item,
        sema.original_range(call.syntax()).file_id.file_id(sema.db),
    )?;
    let expansion = sema.expand_macro_call(call)?.value;
    let mut calls = expansion.descendants().filter_map(ast::MacroCall::cast);
    let output = calls.next()?;
    if calls.next().is_some() || builtin_macro(sema, &output)?.name(sema.db).as_str() != "println" {
        return None;
    }
    Some(output)
}

fn forwarded_template(sema: &Sema<'_>, call: &ast::MacroCall) -> Option<ra_ap_syntax::SyntaxToken> {
    let output = forwarded_println(sema, call)?;
    let tree = output.token_tree()?;
    let first = tree
        .syntax()
        .children_with_tokens()
        .filter(|child| !child.kind().is_trivia())
        .nth(1)?
        .into_token()?;
    let file = sema.original_range(call.syntax()).file_id.file_id(sema.db);
    crate::template::mapped(sema, file, &call.token_tree()?, &first)
}

/// Only accept an exact written operand or subexpression of core's assertion.
pub(crate) fn assertion_expression(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Option<ast::Expr> {
    let range = TextRange::new(span.start.into(), span.end.into());
    let call = enclosing(source, range)?;
    if !crate::assertion_division::core_macro(sema, &call, "assert_eq")? {
        return None;
    }
    find(sema, &call, range, 1, &Some)
}

/// A later block-local macro_rules item can hide the prelude expansion in
/// rust-analyzer. Recover only directly resolvable integer types in that case.
pub(crate) fn before_local_assertion(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Option<Answer> {
    use ra_ap_syntax::ast::HasArgList;
    let range = TextRange::new(span.start.into(), span.end.into());
    let call = enclosing(source, range)?;
    let resolved = sema.resolve_macro_call(&call)?;
    let visible = crate::macro_scope::visible(sema, &call, resolved)?;
    if visible == resolved
        || visible.name(sema.db).as_str() != "assert_eq"
        || !visible.module(sema.db).krate(sema.db).is_builtin(sema.db)
    {
        return None;
    }
    let scope = sema.scope(call.syntax())?;
    let text = source.syntax().text().slice(range).to_string();
    let parsed = ast::Expr::parse(&text, Edition::CURRENT);
    if !parsed.errors().is_empty() {
        return None;
    }
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Unknown parsed expressions have no inferred macro operand type"
    )]
    let ty = match parsed.tree() {
        ast::Expr::CastExpr(cast) => {
            let ast::Type::PathType(path) = cast.ty()? else {
                return None;
            };
            let PathResolution::Def(ModuleDef::BuiltinType(primitive)) =
                scope.speculative_resolve(&path.path()?)?
            else {
                return None;
            };
            primitive.ty(sema.db)
        },
        ast::Expr::MethodCallExpr(method)
            if method.name_ref()?.text() == "abs" && method.arg_list()?.args().next().is_none() =>
        {
            let ast::Expr::PathExpr(receiver) = method.receiver()? else {
                return None;
            };
            let PathResolution::Local(local) = scope.speculative_resolve(&receiver.path()?)? else {
                return None;
            };
            let ty = local.ty(sema.db);
            if !ty.is_int_or_uint() || !ty.as_builtin()?.name().as_str().starts_with('i') {
                return None;
            }
            ty
        },
        _ => return None,
    };
    ty.is_int_or_uint()
        .then(|| Answer::Type(crate::types::convert(sema.db, &ty, 4)))
}

fn has_type(
    sema: &Sema<'_>,
    ty: &Type<'_>,
    kind: FormatCapture,
    display: Option<&crate::debug_display::Display>,
) -> bool {
    if kind == FormatCapture::FunctionItemReference {
        return ty.is_reference()
            && ty
                .strip_references()
                .as_callable(sema.db)
                .is_some_and(|callable| matches!(callable.kind(), CallableKind::Function(_)));
    }
    let ty = ty.strip_references();
    let path = match kind {
        FormatCapture::Str => return ty.is_str(),
        FormatCapture::String => "string::String",
        FormatCapture::Arguments => "fmt::Arguments",
        FormatCapture::FunctionItemReference => return false,
        FormatCapture::DebugDisplay => {
            return display.is_some_and(|scope| scope.available(sema, &ty));
        },
    };
    let Some(adt) = ty.as_adt() else {
        return false;
    };
    let db = sema.db;
    let krate = adt.module(db).krate(db);
    krate.is_builtin(db)
        && ModuleDef::Adt(adt)
            .canonical_path(db, krate.edition(db))
            .as_deref()
            == Some(path)
}

fn recovered_pointer_format(sema: &Sema<'_>, call: &ast::MacroCall) -> bool {
    let Some(resolved) = sema.resolve_macro_call(call) else {
        return false;
    };
    crate::macro_scope::visible(sema, call, resolved).is_some_and(|visible| {
        visible != resolved
            && visible.module(sema.db).krate(sema.db).is_builtin(sema.db)
            && matches!(
                visible.name(sema.db).as_str(),
                "format" | "print" | "println"
            )
    })
}

fn prior_format_binding<'db>(
    sema: &Sema<'db>,
    call: &ast::MacroCall,
    path: &ast::Path,
) -> Option<ra_ap_hir::Local<'db>> {
    let name = path.as_single_name_ref()?;
    let statement = call.syntax().ancestors().find(|node| {
        node.parent()
            .is_some_and(|parent| ast::StmtList::can_cast(parent.kind()))
    })?;
    // A hidden expansion can leave scope at the call without preceding locals.
    // Use the nearest written binding in this block and resolve that node.
    let binding = statement
        .siblings(ra_ap_syntax::Direction::Prev)
        .skip(1)
        .filter_map(ast::LetStmt::cast)
        .filter_map(|statement| statement.pat())
        .flat_map(|pattern| pattern.syntax().descendants())
        .filter_map(ast::IdentPat::cast)
        .find(|binding| {
            use ra_ap_syntax::ast::HasName;
            binding
                .name()
                .is_some_and(|binding_name| binding_name.text() == name.text())
        })?;
    sema.to_def(&binding)
}

fn recovered_function_reference(sema: &Sema<'_>, source: &SourceFile, span: Span) -> Option<bool> {
    let range = TextRange::new(span.start.into(), span.end.into());
    let call = enclosing(source, range)?;
    if !recovered_pointer_format(sema, &call) {
        return None;
    }
    let spelling = source.syntax().text().slice(range).to_string();
    let parsed = ast::Expr::parse(&spelling, Edition::CURRENT);
    if !parsed.errors().is_empty() {
        return None;
    }
    let expression = crate::extraction::ungroup(parsed.tree())?;
    let (path, borrowed) = match expression {
        ast::Expr::PathExpr(path) => (path.path()?, false),
        ast::Expr::RefExpr(reference) => {
            let ast::Expr::PathExpr(path) = crate::extraction::ungroup(reference.expr()?)? else {
                return None;
            };
            (path.path()?, true)
        },
        _ => return None,
    };
    let scope = sema.scope(call.syntax())?;
    if let Some(local) = crate::macro_scope::binding(&scope, &path)
        .or_else(|| prior_format_binding(sema, &call, &path))
    {
        let ty = local.ty(sema.db);
        return Some(if borrowed {
            ty.is_fn()
                && ty
                    .as_callable(sema.db)
                    .is_some_and(|callable| matches!(callable.kind(), CallableKind::Function(_)))
        } else {
            has_type(sema, &ty, FormatCapture::FunctionItemReference, None)
        });
    }
    Some(
        borrowed
            && matches!(
                scope.speculative_resolve(&path),
                Some(PathResolution::Def(ModuleDef::Function(_)))
            ),
    )
}

pub(crate) fn of(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    operand: MacroOperand,
) -> Result<Answer, Reason> {
    if operand == MacroOperand::StandardPrintln {
        let call = crate::answer::node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
        let standard =
            builtin_macro(sema, &call).is_some_and(|item| item.name(sema.db).as_str() == "println");
        return Ok(Answer::Holds(standard));
    }
    if operand == MacroOperand::StandardAssertEq {
        let call = crate::answer::node::<ast::MacroCall>(source, span).ok_or(Reason::NoNode)?;
        let standard = builtin_macro(sema, &call)
            .is_some_and(|item| item.name(sema.db).as_str() == "assert_eq");
        return Ok(Answer::Holds(standard));
    }
    let named_assertion = if operand == MacroOperand::ConstantAssertion {
        let range = TextRange::new(span.start.into(), span.end.into());
        let call = enclosing(source, range).ok_or(Reason::NoNode)?;
        let constant_context = call.syntax().ancestors().any(|node| {
            matches!(
                node.kind(),
                ra_ap_syntax::SyntaxKind::CONST | ra_ap_syntax::SyntaxKind::STATIC
            ) || ast::BlockExpr::cast(node).is_some_and(|block| block.const_token().is_some())
        });
        !constant_context && crate::written_msrv::supports(call.syntax(), (1, 57, 0))?
    } else {
        false
    };
    let display = if operand == MacroOperand::Type(FormatCapture::DebugDisplay) {
        let range = TextRange::new(span.start.into(), span.end.into());
        let call = enclosing(source, range).ok_or(Reason::NoNode)?;
        Some(crate::debug_display::Display::at(sema, &call)?)
    } else {
        None
    };
    let read = |expr: ast::Expr| match operand {
        MacroOperand::StandardFormat | MacroOperand::StandardConcat => {
            let ast::Expr::MacroExpr(expression) = expr else {
                return None;
            };
            // Only identity is needed here. Expansion evidence still requires
            // agreement with the resolver in builtin_macro.
            let call = expression.macro_call()?;
            let item = crate::macro_scope::visible(sema, &call, sema.resolve_macro_call(&call)?)?;
            if !item.module(sema.db).krate(sema.db).is_builtin(sema.db) || item.is_proc_macro() {
                return Some(false);
            }
            let name = if operand == MacroOperand::StandardFormat {
                "format"
            } else {
                "concat"
            };
            Some(item.name(sema.db).as_str() == name)
        },
        MacroOperand::StandardPrintln | MacroOperand::StandardAssertEq => return None,
        MacroOperand::AssertionComparison => assertion_comparison(sema, source, span, &expr),
        MacroOperand::Type(kind) => {
            let ty = sema.type_of_expr(&expr)?.original;
            (!ty.is_unknown()).then(|| has_type(sema, &ty, kind, display.as_ref()))
        },
        MacroOperand::BooleanComparison => comparison(sema, &expr),
        MacroOperand::ConstantAssertion => {
            let evaluated = crate::assertion_constant::boolean(sema, &expr)?;
            Some(!evaluated.named || named_assertion)
        },
    };
    let answer = written_operand(sema, source, span, &read).or_else(|| {
        if operand == MacroOperand::Type(FormatCapture::FunctionItemReference) {
            return recovered_function_reference(sema, source, span);
        }
        if !matches!(
            operand,
            MacroOperand::StandardFormat | MacroOperand::Type(FormatCapture::Arguments)
        ) {
            return None;
        }
        // Cross one same-file declarative wrapper. The forwarded call must
        // resolve to standard println and the inner operand must map exactly.
        let range = TextRange::new(span.start.into(), span.end.into());
        let call = enclosing(source, range)?;
        let output = forwarded_println(sema, &call)?;
        if operand == MacroOperand::Type(FormatCapture::Arguments) {
            let spelling = source.syntax().text().slice(range).to_string();
            let parsed = ast::Expr::parse(&spelling, Edition::CURRENT);
            let ast::Expr::MacroExpr(written) = parsed.tree() else {
                return None;
            };
            let path = written.macro_call()?.path()?.segment()?.name_ref()?;
            if !parsed.errors().is_empty() || path.text() != "format_args" {
                return None;
            }
            return find(sema, &output, range, 4, &|expr| {
                let ast::Expr::MacroExpr(macro_expr) = expr else {
                    return None;
                };
                let item = builtin_macro(sema, &macro_expr.macro_call()?)?;
                Some(item.name(sema.db).as_str() == "format_args")
            });
        }
        find(sema, &output, range, 4, &read)
    });
    // A token inside an argument can disappear or be given an artificial
    // span by a built-in. Only use exact original expression matches.
    Ok(Answer::Holds(answer == Some(true)))
}

fn standard_assertion(sema: &Sema<'_>, call: &ast::MacroCall) -> bool {
    builtin_macro(sema, call)
        .is_some_and(|item| matches!(item.name(sema.db).as_str(), "assert" | "debug_assert"))
}

fn assertion_comparison(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    expression: &ast::Expr,
) -> Option<bool> {
    let range = TextRange::new(span.start.into(), span.end.into());
    let call = enclosing(source, range)?;
    if !standard_assertion(sema, &call) || has_assertion_message(&call)? {
        return Some(false);
    }
    let ast::Expr::BinExpr(comparison) = expression else {
        return Some(false);
    };
    let operator = comparison.op_kind()?;
    let ast::BinaryOp::CmpOp(ast::CmpOp::Eq { negated }) = operator else {
        return Some(false);
    };
    let (left, right) = (comparison.lhs()?, comparison.rhs()?);
    if negated {
        let left_constant = constant_operand(sema, &left)?;
        let right_constant = constant_operand(sema, &right)?;
        if left_constant || right_constant {
            return Some(false);
        }
    }
    Some(debug_assertion_operand(sema, &left)? && debug_assertion_operand(sema, &right)?)
}

fn has_assertion_message(call: &ast::MacroCall) -> Option<bool> {
    let tree = call.token_tree()?;
    let mut after_comma = false;
    for child in tree.syntax().children_with_tokens() {
        if child.kind().is_trivia() {
            continue;
        }
        if let Some(token) = child.as_token()
            && token.text() == ","
        {
            after_comma = true;
            continue;
        }
        if after_comma {
            return Some(true);
        }
    }
    Some(false)
}

fn debug_assertion_operand(sema: &Sema<'_>, expression: &ast::Expr) -> Option<bool> {
    let ty = sema.type_of_expr(expression)?.original;
    if ty.contains_unknown() || ty.is_raw_ptr() {
        return Some(false);
    }
    if let ast::Expr::CallExpr(call) = expression {
        let ast::Expr::PathExpr(path) = call.expr()? else {
            return Some(false);
        };
        let PathResolution::Def(ModuleDef::Function(function)) =
            sema.resolve_path(&path.path()?)?
        else {
            return Some(false);
        };
        let scope = sema.scope(expression.syntax())?;
        if function.module(sema.db).krate(sema.db) != scope.krate() {
            return Some(false);
        }
    }
    if let ast::Expr::MethodCallExpr(call) = expression {
        let function = sema.resolve_method_call(call)?;
        if function.is_const(sema.db) {
            return Some(false);
        }
    }
    let db = sema.db;
    let sized = Trait::lang(
        db,
        sema.scope(expression.syntax())?.krate(),
        LangItem::Sized,
    )?;
    Some(
        ty.impls_trait(db, sized, &[])
            && crate::formatting_borrow::implements_formatting(
                db,
                &ty,
                whippy_evidence::FormattingTrait::Debug,
            )
            && !byte_slice_like(db, &ty),
    )
}

fn constant_operand(sema: &Sema<'_>, expression: &ast::Expr) -> Option<bool> {
    let expression = crate::extraction::ungroup(expression.clone())?;
    match expression {
        ast::Expr::Literal(_) => Some(true),
        ast::Expr::PathExpr(path) => match sema.resolve_path(&path.path()?)? {
            PathResolution::Def(ModuleDef::Const(_)) | PathResolution::ConstParam(_) => Some(true),
            PathResolution::Def(_) | PathResolution::Local(_) => Some(false),
            PathResolution::TypeParam(_)
            | PathResolution::SelfType(_)
            | PathResolution::BuiltinAttr(_)
            | PathResolution::ToolModule(_)
            | PathResolution::DeriveHelper(_) => None,
        },
        ast::Expr::CallExpr(call) => {
            let ast::Expr::PathExpr(callee) = call.expr()? else {
                return None;
            };
            let PathResolution::Def(ModuleDef::Function(function)) =
                sema.resolve_path(&callee.path()?)?
            else {
                return None;
            };
            Some(function.is_const(sema.db))
        },
        ast::Expr::MethodCallExpr(call) => {
            let function = sema.resolve_method_call(&call)?;
            Some(function.is_const(sema.db))
        }
        ast::Expr::PrefixExpr(prefix)
            if matches!(
                prefix.op_kind(),
                Some(ast::UnaryOp::Neg | ast::UnaryOp::Not)
            ) =>
        {
            constant_operand(sema, &prefix.expr()?)
        },
        ast::Expr::CastExpr(cast) => constant_operand(sema, &cast.expr()?),
        ast::Expr::BinExpr(binary)
            if matches!(
                binary.op_kind(),
                Some(
                    ast::BinaryOp::ArithOp(_) | ast::BinaryOp::LogicOp(_) | ast::BinaryOp::CmpOp(_)
                )
            ) && sema
                .type_of_expr(&ast::Expr::BinExpr(binary.clone()))
                .is_some_and(|ty| ty.original.as_builtin().is_some()) =>
        {
            let left = constant_operand(sema, &binary.lhs()?)?;
            let right = constant_operand(sema, &binary.rhs()?)?;
            Some(left && right)
        },
        _ => None,
    }
}

fn byte_slice_like(db: &RootDatabase, ty: &Type<'_>) -> bool {
    fn bytes(ty: &Type<'_>) -> bool {
        ty.as_slice().is_some_and(|element| {
            element
                .as_builtin()
                .is_some_and(|builtin| builtin.name().as_str() == "u8")
        })
    }
    let ty = ty.strip_references();
    if ty.autoderef(db).any(|target| bytes(&target)) {
        return true;
    }
    if ty.as_adt().is_none() {
        return false;
    }

    // The impl index takes an owned type, while trait solving needs the original owner.
    Impl::all_for_type(db, ty.clone())
        .into_iter()
        .any(|implementation| {
            let Some(trait_ref) = implementation.trait_ref(db) else {
                return false;
            };
            let trait_item = trait_ref.trait_();
            if crate::definition::builtin_path(db, ModuleDef::Trait(trait_item)).as_deref()
                != Some("convert::AsRef")
            {
                return false;
            }
            let Some(target) = trait_ref.get_type_argument(1).filter(bytes) else {
                return false;
            };
            let Some(target) = target.try_rebase_into(db, &ty) else {
                return true;
            };
            if !ty.impls_trait(db, trait_item, &[target]) {
                return false;
            }
            let Some(string) = BuiltinType::str().ty(db).try_rebase_into(db, &ty) else {
                return true;
            };
            !ty.impls_trait(db, trait_item, &[string])
        })
}

pub(crate) fn local_macro_invocations(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
) -> Result<Answer, Reason> {
    use ra_ap_hir::HirFileId;

    let definition = crate::answer::node::<ast::MacroRules>(source, span).ok_or(Reason::NoNode)?;
    let HirFileId::FileId(file) = sema.hir_file_for(definition.syntax()) else {
        return Err(Reason::Unresolved);
    };
    let definition_range = definition.syntax().text_range();
    let spans = source
        .syntax()
        .descendants()
        .filter_map(ast::MacroCall::cast)
        .filter_map(|call| {
            let item = sema.resolve_macro_call(&call)?;
            (crate::macro_scope::visible(sema, &call, item) == Some(item)
                && crate::macro_scope::local(sema, item, file.file_id(sema.db))
                    .is_some_and(|local| local.syntax().text_range() == definition_range))
            .then(|| {
                let range = call.syntax().text_range();
                Span {
                    start: range.start().into(),
                    end: range.end().into(),
                }
            })
        })
        .collect();
    Ok(Answer::Spans(spans))
}

fn comparison(sema: &Sema<'_>, expr: &ast::Expr) -> Option<bool> {
    let ty = sema.type_of_expr(expr)?.original;
    if ty.is_unknown() {
        return None;
    }
    let db = sema.db;
    if !ty.is_copy(db) {
        return Some(false);
    }
    if ty.is_bool() {
        return Some(true);
    }
    let krate = sema.scope(expr.syntax())?.krate();
    let not = Trait::lang(db, krate, LangItem::Not)?;
    let output = not.items(db).into_iter().find_map(|item| match item {
        AssocItem::TypeAlias(alias) if alias.name(db).as_str() == "Output" => Some(alias),
        AssocItem::Function(_) | AssocItem::Const(_) | AssocItem::TypeAlias(_) => None,
    })?;
    Some(
        ty.impls_trait(db, not, &[])
            && ty
                .normalize_trait_assoc_type(db, &[], output)
                .is_some_and(|output| output.is_bool()),
    )
}

pub(crate) fn capture(
    sema: &Sema<'_>,
    source: &SourceFile,
    span: Span,
    kind: FormatCapture,
) -> Result<Answer, Reason> {
    let range = TextRange::new(span.start.into(), span.end.into());
    let call = enclosing(source, range).ok_or(Reason::NoNode)?;
    let token = source
        .syntax()
        .covering_element(range)
        .into_token()
        .and_then(ast::String::cast)
        .ok_or(Reason::NoNode)?;
    if builtin_macro(sema, &call).is_none()
        && !(kind == FormatCapture::DebugDisplay
            && crate::debug_display::forwarded_literal(sema, &call, &token))
        && !(kind == FormatCapture::Arguments
            && forwarded_template(sema, &call).is_some_and(|written| written == *token.syntax()))
        && !(kind == FormatCapture::FunctionItemReference && recovered_pointer_format(sema, &call))
    {
        return Err(Reason::Unresolved);
    }
    let offset = range
        .checked_sub(token.syntax().text_range().start())
        .ok_or(Reason::NoNode)?;
    let name = token
        .text()
        .get(usize::from(offset.start())..usize::from(offset.end()))
        .ok_or(Reason::NoNode)?;
    let parsed = ast::Expr::parse(name, Edition::CURRENT);
    if !parsed.errors().is_empty() {
        return Ok(Answer::Holds(false));
    }
    let ast::Expr::PathExpr(path) = parsed.tree() else {
        return Ok(Answer::Holds(false));
    };
    let path = path.path().ok_or(Reason::NoNode)?;
    let scope = sema.scope(call.syntax()).ok_or(Reason::Unresolved)?;
    let resolved = scope.speculative_resolve(&path);
    let ty = if let Some(PathResolution::Local(local)) = resolved {
        local.ty(sema.db)
    } else if let Some(PathResolution::Def(ModuleDef::Const(item))) = resolved {
        item.ty(sema.db)
    } else if kind == FormatCapture::FunctionItemReference
        && recovered_pointer_format(sema, &call)
        && let Some(local) = prior_format_binding(sema, &call, &path)
    {
        local.ty(sema.db)
    } else {
        return Ok(Answer::Holds(false));
    };
    let display = if kind == FormatCapture::DebugDisplay {
        Some(crate::debug_display::Display::at(sema, &call)?)
    } else {
        None
    };
    Ok(Answer::Holds(has_type(sema, &ty, kind, display.as_ref())))
}
