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
    update: Option<TextRange>,
    constructors: Vec<TextRange>,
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
        let constructors = empty_constructor_questions(&function);
        let minimum = if integer_mut_update {
            (1, 83)
        } else if array_identity {
            (1, 51)
        } else if in_impl {
            crate::const_record::minimum(&function)
                .or_else(|| constructors.as_ref().map(|_| (1, 46)))?
        } else {
            function.abi().map_or(Some((1, 46)), |abi| supported_abi_minimum(&abi))?
        };
        if !crate::written_msrv::supports_at(node, minimum)
            || function.name()?.text() == "main"
            || function.const_token().is_some()
            || function.async_token().is_some()
            || function.body().is_none()
            || has_excluded_ancestor(node)
            || has_test_attribute(&function)
            || has_procedural_macro_attribute(&function)
            || (!simple_generics(&function) && !array_identity)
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
        let mut update = None;
        match (statements.statements().next(), tail) {
            (None, Some(ast::Expr::PathExpr(_))) if array_identity => {},
            (None, Some(ast::Expr::RecordExpr(_))) if in_impl => {},
            (None, Some(ast::Expr::CallExpr(_))) if !in_impl && parameter.is_none() => {
                if constructors.is_none() {
                    return None;
                }
            },
            (Some(ast::Stmt::LetStmt(_)), Some(ast::Expr::RecordExpr(_))) if in_impl => {
                if constructors.is_none() {
                    return None;
                }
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
                update = Some(dereference.syntax().text_range());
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
        let mut constructor_ranges = constructors
            .unwrap_or_default()
            .into_iter()
            .map(|(range, _)| range)
            .collect::<Vec<_>>();
        constructor_ranges.sort_unstable_by_key(|range| (range.start(), range.end()));
        constructor_ranges.dedup();
        Some(Self {
            range: TextRange::new(start, node.text_range().end()),
            insertion: TextRange::empty(insertion),
            replacement,
            written: crate::written_msrv::inherited(node)?,
            minimum,
            update,
            constructors: constructor_ranges,
        })
    }

    #[must_use]
    pub fn questions(&self) -> Vec<Ask> {
        let mut questions = self
            .constructors
            .iter()
            .flat_map(|range| {
                [StandardItem::StringNew, StandardItem::VecNew]
                    .map(|item| crate::ask(*range, Want::StandardItem(item)))
            })
            .collect::<Vec<_>>();
        questions.extend(self.update_question());
        questions
    }

    #[must_use]
    pub fn update_question(&self) -> Option<whippy_evidence::Ask> {
        self.update
            .map(|range| crate::ask(range, whippy_evidence::Want::Type))
    }

    /// Integer spellings can denote local types with overloaded assignment.
    #[must_use]
    pub fn supported_update(&self, facts: Option<&whippy_evidence::Facts>) -> bool {
        let update_supported = self.update_question().is_none_or(|q| {
            matches!(
                facts.and_then(|f| f.type_of(q.span)),
                Some(whippy_evidence::Type::Integer(_))
            )
        });
        update_supported
            && self.constructors.iter().all(|range| {
                facts.is_some_and(|facts| {
                    [StandardItem::StringNew, StandardItem::VecNew]
                        .into_iter()
                        .any(|item| facts.holds(crate::span(*range), Want::StandardItem(item)))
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
    let Some(ast::Type::PathType(path_type)) = reference.ty() else {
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

fn empty_constructor_questions(function: &ast::Fn) -> Option<Vec<(TextRange, StandardItem)>> {
    let inputs = function.param_list()?;
    if inputs.self_param().is_some() {
        return None;
    }
    let mut params = inputs.params();
    let parameter = params.next();
    if params.next().is_some() {
        return None;
    }
    let parameter_name = parameter
        .as_ref()
        .and_then(|parameter| parameter.pat())
        .and_then(|pattern| ast::IdentPat::cast(pattern.syntax().clone()))
        .and_then(|pattern| pattern.name())
        .map(|name| name.text().to_string());
    if parameter.is_some() && parameter_name.is_none() {
        return None;
    }

    let body = function.body()?;
    let statements = body.stmt_list()?;
    let mut statements_iter = statements.statements();
    let local = match statements_iter.next() {
        None => None,
        Some(ast::Stmt::LetStmt(binding)) if statements_iter.next().is_none() => {
            if binding.mut_token().is_some() || binding.else_branch().is_some() {
                return None;
            }
            let initializer = binding.initializer()?;
            if !matches!(initializer, ast::Expr::CallExpr(_)) {
                return None;
            }
            let name = binding
                .pat()
                .and_then(|pattern| ast::IdentPat::cast(pattern.syntax().clone()))?
                .name()?
                .text()
                .to_string();
            Some((name, initializer.syntax().text_range()))
        },
        Some(_) => return None,
    };
    let tail = statements.tail_expr()?;
    if function.ret_type()?.ty()?.syntax().text().to_string() != "Self" {
        if local.is_some() || parameter.is_some() || !matches!(tail, ast::Expr::CallExpr(_)) {
            return None;
        }
        let ast::Expr::CallExpr(call) = tail else {
            return None;
        };
        if call.arg_list()?.args().next().is_some() {
            return None;
        }
        let range = call.syntax().text_range();
        return Some(vec![
            (range, StandardItem::StringNew),
            (range, StandardItem::VecNew),
        ]);
    }

    let implementation = ast::Impl::cast(function.syntax().parent()?.parent()?)?;
    if implementation.trait_().is_some()
        || implementation.generic_param_list().is_some()
        || implementation.where_clause().is_some()
        || function.generic_param_list().is_some()
        || function.where_clause().is_some()
    {
        return None;
    }
    let ast::Expr::RecordExpr(record) = tail else {
        return None;
    };
    if record.path()?.syntax().text().to_string() != "Self" {
        return None;
    }
    let fields = record.record_expr_field_list()?;
    if fields.spread().is_some() {
        return None;
    }

    let local_name = local.as_ref().map(|(name, _)| name.as_str());
    let mut local_uses = 0usize;
    let mut parameter_uses = 0usize;
    let mut requirements = Vec::new();
    if let Some((_, range)) = local.as_ref() {
        requirements.push((*range, StandardItem::StringNew));
        requirements.push((*range, StandardItem::VecNew));
    }
    for field in fields.fields() {
        let expression = field.expr()?;
        match expression {
            ast::Expr::CallExpr(call) if call.arg_list()?.args().next().is_none() => {
                let range = call.syntax().text_range();
                requirements.push((range, StandardItem::StringNew));
                requirements.push((range, StandardItem::VecNew));
            },
            ast::Expr::PathExpr(path) => {
                let name = path.path()?.as_single_name_ref()?.text();
                if name == "None" {
                    continue;
                }
                if local_name == Some(name) && path.path()?.qualifier().is_none() {
                    local_uses += 1;
                    continue;
                }
                if parameter_name.as_deref() == Some(name) && path.path()?.qualifier().is_none() {
                    parameter_uses += 1;
                    continue;
                }
                return None;
            },
            ast::Expr::Literal(literal)
                if matches!(literal.kind(), ast::LiteralKind::IntNumber(_)) => {},
            _ => return None,
        }
    }
    if requirements.is_empty()
        || local.as_ref().is_some_and(|_| local_uses != 1)
        || (parameter.is_some() && parameter_uses != 1)
        || (parameter.is_none() && parameter_uses != 0)
    {
        return None;
    }
    Some(requirements)
}

fn supported_abi_minimum(abi: &ast::Abi) -> Option<(u32, u32)> {
    let token = abi.string_token();
    match token.as_ref().map(|token| token.text()) {
        None | Some("\"C\"") => Some((1, 62)),
        Some("\"C-unwind\"") | Some("\"system\"") | Some("\"system-unwind\"") => Some((1, 83)),
        _ => None,
    }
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
