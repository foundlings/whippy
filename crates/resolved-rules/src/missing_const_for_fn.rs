use ra_ap_syntax::{
    AstNode, TextRange, ast,
    ast::{HasName, HasTypeBounds, HasAttrs, HasGenericParams, HasVisibility},
};
use whippy_candidate::Candidate;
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
    replacement: &'static str,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        let in_impl = node
            .ancestors()
            .any(|item| ast::Impl::can_cast(item.kind()));
        let array_identity = borrowed_array_identity_method(&function);
        let minimum = if array_identity {
            (1, 51)
        } else if in_impl {
            crate::const_record::minimum(&function)?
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
        if array_identity {
            return Self::new(&function, node, minimum);
        }
        if function.abi().is_some() && (statements.statements().next().is_some() || tail.is_some())
        {
            return None;
        }
        match (statements.statements().next(), tail) {
            (None, Some(ast::Expr::RecordExpr(_))) if in_impl => {},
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
        })
    }

    fn new(
        function: &ast::Fn,
        node: &ra_ap_syntax::SyntaxNode,
        minimum: (u32, u32),
    ) -> Option<Self> {
        let start = function.fn_token()?.text_range().start();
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

fn borrowed_array_identity_method(function: &ast::Fn) -> bool {
    if function.abi().is_some() || function.unsafe_token().is_some() {
        return false;
    }
    let Some(implementation) = function.syntax().ancestors().find_map(ast::Impl::cast) else {
        return false;
    };
    if implementation.trait_().is_some() || implementation.where_clause().is_some() {
        return false;
    }
    let Some(receiver) = function
        .param_list()
        .and_then(|parameters| parameters.self_param())
    else {
        return false;
    };
    if receiver.amp_token().is_none() || receiver.mut_token().is_some() || receiver.ty().is_some() {
        return false;
    }
    let Some(parameters) = function.param_list() else {
        return false;
    };
    let mut arguments = parameters.params();
    let Some(argument) = arguments.next() else {
        return false;
    };
    if arguments.next().is_some() {
        return false;
    }
    let Some(ast::Type::RefType(reference)) = argument.ty() else {
        return false;
    };
    if reference.mut_token().is_some() {
        return false;
    }
    let Some(ast::Type::ArrayType(array)) = reference.ty() else {
        return false;
    };
    let Some(argument_name) = argument
        .pat()
        .and_then(|pattern| ast::IdentPat::cast(pattern.syntax().clone()))
        .and_then(|pattern| pattern.name())
    else {
        return false;
    };
    let Some(ast::Expr::PathExpr(returned)) = function
        .body()
        .and_then(|body| body.stmt_list())
        .and_then(|statements| statements.tail_expr())
    else {
        return false;
    };
    if returned
        .path()
        .and_then(|path| path.as_single_name_ref())
        .is_none_or(|name| name.text() != argument_name.text())
    {
        return false;
    }
    let Some(return_type) = function.ret_type().and_then(|return_type| return_type.ty()) else {
        return false;
    };
    let Some(argument_type) = argument.ty() else {
        return false;
    };
    if compact_type(return_type.syntax()) != compact_type(argument_type.syntax()) {
        return false;
    }
    let Some(generics) = function.generic_param_list() else {
        return false;
    };
    if function.where_clause().is_some() || generics.generic_params().count() != 3 {
        return false;
    }
    let mut const_name = None;
    let mut lifetime_count = 0;
    let mut type_count = 0;
    for parameter in generics.generic_params() {
        match parameter {
            ast::GenericParam::LifetimeParam(_) => lifetime_count += 1,
            ast::GenericParam::TypeParam(parameter)
                if parameter.type_bound_list().is_none() && parameter.default_type().is_none() =>
            {
                type_count += 1;
            },
            ast::GenericParam::ConstParam(parameter) => {
                let text = parameter.syntax().text().to_string();
                let compact = text
                    .chars()
                    .filter(|character| !character.is_whitespace())
                    .collect::<String>();
                let Some(name) = compact
                    .strip_prefix("const")
                    .and_then(|rest| rest.strip_suffix(":usize"))
                else {
                    return false;
                };
                if name.is_empty() || const_name.replace(name.to_owned()).is_some() {
                    return false;
                }
            },
            _ => return false,
        }
    }
    let Some(const_name) = const_name else {
        return false;
    };
    lifetime_count == 1
        && type_count == 1
        && compact_type(array.syntax()).ends_with(&format!(";{const_name}]"))
}

fn compact_type(node: &ra_ap_syntax::SyntaxNode) -> String {
    node.text()
        .to_string()
        .chars()
        .filter(|character| !character.is_whitespace())
        .collect()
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
