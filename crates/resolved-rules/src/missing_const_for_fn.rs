use ra_ap_syntax::{
    AstNode, TextRange, ast,
    ast::{HasArgList, HasName, HasTypeBounds, HasAttrs, HasGenericParams, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, StandardItem, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::missing_const_for_fn",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    pub insertion: TextRange,
    written: crate::written_msrv::Msrv,
    minimum: (u32, u32),
    question: Option<Ask>,
    replacement: &'static str,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        let in_impl = node
            .ancestors()
            .any(|item| ast::Impl::can_cast(item.kind()));
        let array_identity = in_impl && borrowed_array_identity_method(&function).is_some();
        let integer_mut_update = !in_impl && integer_mut_update(&function);
        let constructors = empty_constructor(&function, in_impl);
        let indexed = if in_impl {
            None
        } else {
            copy_array_index(&function)
        };
        let minimum = if indexed.is_some() {
            (1, 61)
        } else if integer_mut_update {
            (1, 83)
        } else if array_identity {
            (1, 51)
        } else if in_impl {
            crate::const_record::minimum(&function)
                .or_else(|| constructors.as_ref().map(|_| (1, 46)))?
        } else {
            function
                .abi()
                .map_or(Some((1, 46)), |abi| supported_abi_minimum(&abi))?
        };
        if !crate::written_msrv::supports_at(node, minimum)
            || function.name()?.text() == "main"
            || function.const_token().is_some()
            || function.async_token().is_some()
            || function.body().is_none()
            || has_excluded_ancestor(node)
            || has_test_attribute(&function)
            || has_procedural_macro_attribute(&function)
            || (!simple_generics(&function) && !array_identity && indexed.is_none())
        {
            return None;
        }
        let inputs = function.param_list()?;
        if function.abi().is_some() && inputs.params().next().is_some() {
            return None;
        }
        if inputs.syntax().descendants().any(|node| {
            ast::ImplTraitType::can_cast(node.kind()) || ast::MacroCall::can_cast(node.kind())
        }) {
            return None;
        }
        let mut parameters = inputs.params();
        let parameter = parameters.next();
        if parameters.next().is_some() {
            return None;
        }
        let body = function.body()?;
        let statements = body.stmt_list()?;
        let tail = statements.tail_expr();

        if function.abi().is_some() && (statements.statements().next().is_some() || tail.is_some())
        {
            return None;
        }
        let mut integer_operand = None;
        match (statements.statements().next(), tail) {
            (None, Some(ast::Expr::IndexExpr(_))) if indexed.is_some() => {},
            (None, Some(ast::Expr::PathExpr(_))) if array_identity => {},
            (None, Some(ast::Expr::RecordExpr(_))) if in_impl => {},
            (None, Some(ast::Expr::CallExpr(_))) if !in_impl && parameter.is_none() => {
                constructors?;
            },
            (Some(ast::Stmt::LetStmt(_)), Some(ast::Expr::RecordExpr(_))) if in_impl => {
                constructors?;
            },
            (None, Some(ast::Expr::BinExpr(binary))) if !in_impl => {
                integer_operand = Some(arithmetic_tail(&function, parameter?, binary)?);
            },
            (None, None) if parameter.is_none() => {},
            (None, Some(ast::Expr::Literal(literal)))
                if matches!(literal.kind(), ast::LiteralKind::IntNumber(_)) =>
            {
                if parameter.is_some() {
                    return None;
                }
            },
            (Some(ast::Stmt::LetStmt(binding)), Some(ast::Expr::PathExpr(path))) => {
                let initializer = binding.initializer()?;
                let ast::Expr::Literal(literal) = initializer else {
                    return None;
                };
                if !matches!(literal.kind(), ast::LiteralKind::IntNumber(_)) {
                    return None;
                }
                let binding_name = binding
                    .pat()
                    .and_then(|pattern| ast::IdentPat::cast(pattern.syntax().clone()))?
                    .name()?;
                if path.path()?.qualifier().is_some() {
                    return None;
                }
                let returned_name = path.path()?.segment()?.name_ref()?;
                if binding_name.text() != returned_name.text() {
                    return None;
                }
                if statements.statements().count() != 1 {
                    return None;
                }
                if parameter.is_some() {
                    return None;
                }
            },
            (Some(ast::Stmt::ExprStmt(statement)), None)
                if integer_mut_update && parameter.is_some() =>
            {
                if statements.statements().nth(1).is_some() {
                    return None;
                }
                let ast::Expr::BinExpr(assignment) = statement.expr()? else {
                    return None;
                };
                let ast::BinaryOp::Assignment {
                    op: Some(ast::ArithOp::Add | ast::ArithOp::Sub),
                } = assignment.op_kind()?
                else {
                    return None;
                };
                let ast::Expr::PrefixExpr(dereference) = assignment.lhs()? else {
                    return None;
                };
                integer_operand = Some(dereference.syntax().text_range());
                if dereference.op_kind()? != ast::UnaryOp::Deref {
                    return None;
                }
                let ast::Expr::PathExpr(path) = dereference.expr()? else {
                    return None;
                };
                let target = path.path()?.as_single_name_ref()?;
                let parameter_name = parameter?
                    .pat()
                    .and_then(|pattern| ast::IdentPat::cast(pattern.syntax().clone()))?
                    .name()?;
                if target.text() != parameter_name.text()
                    || !matches!(assignment.rhs()?, ast::Expr::Literal(literal)
                        if matches!(literal.kind(), ast::LiteralKind::IntNumber(_)))
                {
                    return None;
                }
            },
            (None, Some(ast::Expr::PathExpr(path))) if parameter.is_some() => {
                let parameter_name = parameter?
                    .pat()
                    .and_then(|pattern| ast::IdentPat::cast(pattern.syntax().clone()))?
                    .name()?;
                if path.path()?.qualifier().is_some() {
                    return None;
                }
                let returned_name = path.path()?.segment()?.name_ref()?;
                if parameter_name.text() != returned_name.text() {
                    return None;
                }
            },
            _ => return None,
        };
        let start = function
            .unsafe_token()
            .or_else(|| function.abi().and_then(|abi| abi.extern_token()))
            .or_else(|| function.fn_token())?
            .text_range()
            .start();
        let (insertion, replacement, start) = match function.visibility() {
            Some(vis) => (
                vis.syntax().text_range().end(),
                " const",
                vis.syntax().text_range().start(),
            ),
            None => (start, "const ", start),
        };
        Some(Self {
            range: TextRange::new(start, node.text_range().end()),
            insertion: TextRange::empty(insertion),
            replacement,
            written: crate::written_msrv::inherited(node)?,
            minimum,
            question: integer_operand
                .map(|range| crate::ask(range, Want::Type))
                .or(indexed)
                .or(constructors),
        })
    }

    #[must_use]
    pub fn questions(&self) -> Option<Ask> {
        self.question
    }

    #[must_use]
    pub fn supported_update(&self, facts: Option<&whippy_evidence::Facts>) -> bool {
        self.question.is_none_or(|q| {
            facts.is_some_and(|facts| {
                if q.want == Want::Type {
                    matches!(
                        facts.type_of(q.span),
                        Some(whippy_evidence::Type::Integer(_))
                    )
                } else {
                    facts.holds(q.span, q.want)
                }
            })
        })
    }

    #[must_use]
    pub fn edit(
        &self,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<crate::SourceEdit> {
        if self.written == crate::written_msrv::Msrv::Unspecified {
            let supported = match configured {
                Some(text) => crate::written_msrv::parse(text)? >= self.minimum,
                None => manifest.is_none_or(|version| {
                    version >= (u64::from(self.minimum.0), u64::from(self.minimum.1))
                }),
            };
            if !supported {
                return None;
            }
        }
        Some(crate::SourceEdit {
            range: self.insertion,
            replacement: self.replacement.to_owned(),
        })
    }

    #[must_use]
    pub fn candidate(&self) -> Candidate {
        Candidate {
            lint: &LINT,
            range: self.range,
            message: "this could be a `const fn`",
        }
    }
}

fn integer_mut_update(function: &ast::Fn) -> bool {
    let Some(parameter) = function.param_list().and_then(|inputs| {
        let mut parameters = inputs.params();
        let parameter = parameters.next()?;
        parameters.next().is_none().then_some(parameter)
    }) else {
        return false;
    };
    let Some(ast::Type::RefType(reference)) = parameter.ty() else {
        return false;
    };
    if reference.mut_token().is_none() {
        return false;
    }
    reference.ty().is_some_and(|ty| integer_type(&ty))
}

fn arithmetic_tail(
    function: &ast::Fn,
    parameter: ast::Param,
    binary: ast::BinExpr,
) -> Option<TextRange> {
    let ty = parameter.ty()?;
    if function.generic_param_list().is_some()
        || function.where_clause().is_some()
        || !integer_type(&ty)
        || ty.syntax().text() != function.ret_type()?.ty()?.syntax().text()
        || !matches!(
            binary.op_kind()?,
            ast::BinaryOp::ArithOp(ast::ArithOp::Add | ast::ArithOp::Sub | ast::ArithOp::Mul)
        )
        || !matches!(binary.rhs()?, ast::Expr::Literal(literal) if matches!(literal.kind(), ast::LiteralKind::IntNumber(_)))
    {
        return None;
    }
    let ast::Expr::PathExpr(left) = binary.lhs()? else {
        return None;
    };
    (left.path()?.as_single_name_ref()?.text() == binding_name(parameter.pat()?)?.text())
        .then(|| left.syntax().text_range())
}

fn integer_type(ty: &ast::Type) -> bool {
    let ast::Type::PathType(path_type) = ty else {
        return false;
    };
    let Some(path) = path_type.path() else {
        return false;
    };
    path.as_single_name_ref().is_some_and(|name| {
        matches!(
            name.text(),
            "i8" | "i16"
                | "i32"
                | "i64"
                | "i128"
                | "isize"
                | "u8"
                | "u16"
                | "u32"
                | "u64"
                | "u128"
                | "usize"
        )
    })
}

fn binding_name(pattern: ast::Pat) -> Option<ast::Name> {
    let ast::Pat::IdentPat(binding) = pattern else {
        return None;
    };
    if binding.ref_token().is_some()
        || binding.mut_token().is_some()
        || binding.at_token().is_some()
    {
        return None;
    }
    binding.name()
}

fn empty_call(expr: ast::Expr, item: StandardItem) -> Option<Ask> {
    let ast::Expr::CallExpr(call) = expr else {
        return None;
    };
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    let path = path.path()?;
    let owner = if item == StandardItem::StringNew {
        "String"
    } else if item == StandardItem::VecNew {
        "Vec"
    } else {
        return None;
    };
    if call.arg_list()?.args().next().is_some()
        || path.segment()?.name_ref()?.text() != "new"
        || path.qualifier()?.segment()?.name_ref()?.text() != owner
    {
        return None;
    }
    Some(crate::ask(
        call.syntax().text_range(),
        Want::StandardItem(item),
    ))
}

fn empty_constructor(function: &ast::Fn, in_impl: bool) -> Option<Ask> {
    let body = function.body()?.stmt_list()?;
    let tail = body.tail_expr()?;
    let params = function.param_list()?;
    let mut statements = body.statements();
    if !in_impl {
        return empty_call(tail, StandardItem::StringNew);
    }
    let ast::Expr::RecordExpr(record) = tail else {
        return None;
    };
    let implementation = ast::Impl::cast(function.syntax().parent()?.parent()?)?;
    let fields = record.record_expr_field_list()?;
    if implementation.trait_().is_some()
        || implementation.where_clause().is_some()
        || params.self_param().is_some()
        || fields.dotdot_token().is_some()
        || function.ret_type()?.ty()?.syntax().text() != "Self"
        || record.path()?.syntax().text() != "Self"
    {
        return None;
    }
    let mut fields = fields.fields();
    let first = fields.next()?;
    let Some(statement) = statements.next() else {
        if params.params().next().is_some() || fields.next().is_some() {
            return None;
        }
        return empty_call(first.expr()?, StandardItem::VecNew);
    };
    let ast::Stmt::LetStmt(local) = statement else {
        return None;
    };
    let second = fields.next()?;
    if local.let_else().is_some()
        || statements.next().is_some()
        || fields.next().is_some()
        || first.colon_token().is_some()
        || second.colon_token().is_some()
    {
        return None;
    }
    let parameter = binding_name(params.params().next()?.pat()?)?;
    let bound = binding_name(local.pat()?)?;
    let a = first.syntax().text();
    let b = second.syntax().text();
    if parameter.text() == bound.text()
        || !((a == parameter.text() && b == bound.text())
            || (b == parameter.text() && a == bound.text()))
    {
        return None;
    }
    empty_call(local.initializer()?, StandardItem::VecNew)
}

fn supported_abi_minimum(abi: &ast::Abi) -> Option<(u32, u32)> {
    let token = abi.string_token();
    match token.as_ref().map(|token| token.text()) {
        None | Some("\"C\"") => Some((1, 62)),
        Some("\"C-unwind\"") | Some("\"system\"") | Some("\"system-unwind\"") => Some((1, 83)),
        _ => None,
    }
}

fn copy_array_index(function: &ast::Fn) -> Option<Ask> {
    let mut generics = function.generic_param_list()?.generic_params();
    let ast::GenericParam::TypeParam(element) = generics.next()? else {
        return None;
    };
    if generics.next().is_some()
        || function.where_clause().is_some()
        || element.default_type().is_some()
        || element.type_bound_list()?.syntax().text() != "Copy"
    {
        return None;
    }
    let parameter = function.param_list()?.params().next()?;
    let ast::Type::ArrayType(array) = parameter.ty()? else {
        return None;
    };
    let name = element.name()?;
    if array.ty()?.syntax().text() != name.text()
        || function.ret_type()?.ty()?.syntax().text() != name.text()
    {
        return None;
    }
    let ast::Expr::IndexExpr(index) = function.body()?.stmt_list()?.tail_expr()? else {
        return None;
    };
    let ast::Expr::PathExpr(base) = index.base()? else {
        return None;
    };
    if base.path()?.as_single_name_ref()?.text() != binding_name(parameter.pat()?)?.text()
        || decimal_index(index.index()?)? >= decimal_index(array.const_arg()?.expr()?)?
    {
        return None;
    }
    Some(crate::ask(base.syntax().text_range(), Want::CopyValue))
}

fn decimal_index(expr: ast::Expr) -> Option<u128> {
    let ast::Expr::Literal(literal) = expr else {
        return None;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    if number.radix() != ast::Radix::Decimal || !matches!(number.suffix(), None | Some("usize")) {
        return None;
    }
    number.value().ok()
}

fn simple_generics(function: &ast::Fn) -> bool {
    let Some(generics) = function.generic_param_list() else {
        return true;
    };
    generics.generic_params().all(|parameter| match parameter {
        ast::GenericParam::TypeParam(parameter) => {
            parameter.type_bound_list().is_none() && parameter.default_type().is_none()
        },
        ast::GenericParam::LifetimeParam(_) => true,
        ast::GenericParam::ConstParam(_) => false,
    }) && function.where_clause().is_none()
}

fn borrowed_array_identity_method(function: &ast::Fn) -> Option<()> {
    let implementation = ast::Impl::cast(function.syntax().parent()?.parent()?)?;
    let inputs = function.param_list()?;
    let receiver = inputs.self_param()?;
    if implementation.trait_().is_some()
        || implementation.where_clause().is_some()
        || function.abi().is_some()
        || function.unsafe_token().is_some()
        || function.where_clause().is_some()
        || receiver.amp_token().is_none()
        || receiver.mut_token().is_some()
        || receiver.ty().is_some()
    {
        return None;
    }
    let argument = inputs.params().next()?;
    let ast::Type::RefType(reference) = argument.ty()? else {
        return None;
    };
    let ast::Type::ArrayType(array) = reference.ty()? else {
        return None;
    };
    let ast::Pat::IdentPat(binding) = argument.pat()? else {
        return None;
    };
    let body = function.body()?.stmt_list()?;
    let ast::Expr::PathExpr(returned) = body.tail_expr()? else {
        return None;
    };
    if body.statements().next().is_some()
        || reference.mut_token().is_some()
        || returned.path()?.as_single_name_ref()?.text() != binding.name()?.text()
        || function.ret_type()?.ty()?.syntax().text().to_string()
            != reference.syntax().text().to_string()
    {
        return None;
    }
    let mut length = None;
    for param in function.generic_param_list()?.generic_params() {
        match param {
            ast::GenericParam::LifetimeParam(_) => {},
            ast::GenericParam::TypeParam(ty)
                if ty.type_bound_list().is_none() && ty.default_type().is_none() => {},
            ast::GenericParam::ConstParam(value)
                if length.is_none()
                    && value.default_val().is_none()
                    && value.ty()?.syntax().text() == "usize" =>
            {
                length = Some(value.name()?)
            },
            _ => return None,
        }
    }
    (array.const_arg()?.syntax().text() == length?.text()).then_some(())
}

fn has_test_attribute(function: &ast::Fn) -> bool {
    function.attrs().any(|attribute| {
        let text = attribute.syntax().text().to_string();
        text.contains("test") || text.contains("bench")
    })
}

fn has_procedural_macro_attribute(function: &ast::Fn) -> bool {
    function
        .attrs()
        .any(|attribute| attribute.syntax().text().to_string().contains("proc_macro"))
}

fn has_excluded_ancestor(node: &ra_ap_syntax::SyntaxNode) -> bool {
    node.ancestors().any(|ancestor| {
        ast::Trait::can_cast(ancestor.kind())
            || ast::MacroRules::can_cast(ancestor.kind())
            || ast::MacroCall::can_cast(ancestor.kind())
            || ast::AnyHasAttrs::cast(ancestor.clone()).is_some_and(|owner| {
                owner
                    .attrs()
                    .any(|attribute| attribute.syntax().text().to_string().contains("cfg(test)"))
            })
    })
}

#[cfg(test)]
#[path = "tests/missing_const_for_fn.rs"]
mod tests;
