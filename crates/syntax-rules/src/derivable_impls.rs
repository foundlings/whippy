use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxNode,
    ast::{self, HasArgList, HasAttrs, HasGenericArgs, HasGenericParams, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::derivable_impls",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub struct Site {
    pub candidate: Candidate,
    /// Some marks enum Default; its inner value is a written scoped minimum.
    pub enum_msrv: Option<Option<(u32, u32)>>,
}

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let candidate = check(node)?;
    Some(Site {
        candidate,
        enum_msrv: enum_msrv(node),
    })
}

fn standard_default(implementation: &ast::Impl) -> bool {
    let Some(trait_path) = implementation.trait_() else {
        return false;
    };
    let path = trait_path.syntax().text().to_string().replace(' ', "");
    matches!(
        path.as_str(),
        "Default" | "std::default::Default" | "core::default::Default"
    )
}

fn path_names(path: &ast::Path) -> Option<Vec<String>> {
    let mut names = Vec::new();
    let mut current = Some(path.clone());
    while let Some(path) = current {
        let segment = path.segment()?;
        let name = segment
            .name_ref()
            .map(|name| name.text().to_string())
            .or_else(|| (segment.syntax().text() == "Self").then(|| "Self".to_owned()))?;
        names.push(name);
        current = path.qualifier();
    }
    names.reverse();
    Some(names)
}

fn self_type_name(implementation: &ast::Impl) -> Option<String> {
    let ast::Type::PathType(ty) = implementation.self_ty()? else {
        return None;
    };
    let segment = ty.path()?.segment()?;
    if segment.generic_arg_list().is_some_and(|arguments| {
        arguments
            .generic_args()
            .any(|argument| !matches!(argument, ast::GenericArg::LifetimeArg(_)))
    }) {
        return None;
    }
    Some(segment.name_ref()?.text().to_string())
}

fn has_type_or_const_parameters(root: &SyntaxNode, type_name: &str) -> bool {
    root.descendants().any(|node| {
        let Some(item) = ast::AnyHasName::cast(node.clone()) else {
            return false;
        };
        if !item.name().is_some_and(|name| name.text() == type_name) {
            return false;
        }
        ast::AnyHasGenericParams::cast(node)
            .and_then(|item| item.generic_param_list())
            .is_some_and(|parameters| {
                parameters.generic_params().any(|parameter| {
                    matches!(
                        parameter,
                        ast::GenericParam::TypeParam(_) | ast::GenericParam::ConstParam(_)
                    )
                })
            })
    })
}

fn same_item_scope(left: &SyntaxNode, right: &SyntaxNode) -> bool {
    let scope = |node: &SyntaxNode| {
        node.ancestors().find(|ancestor| {
            ast::ItemList::can_cast(ancestor.kind()) || ast::SourceFile::can_cast(ancestor.kind())
        })
    };
    match (scope(left), scope(right)) {
        (Some(left_scope), Some(right_scope)) => {
            left_scope.text_range() == right_scope.text_range()
        },
        _ => false,
    }
}

fn has_standard_default(node: &SyntaxNode, root: &SyntaxNode, type_name: &str) -> bool {
    root.descendants()
        .filter_map(ast::Impl::cast)
        .any(|implementation| {
            self_type_name(&implementation).as_deref() == Some(type_name)
                && standard_default(&implementation)
                && same_item_scope(node, implementation.syntax())
                && !local_default_shadows(implementation.syntax())
        })
}

fn default_path(node: &SyntaxNode, names: &[String], root: &SyntaxNode) -> bool {
    match names {
        [trait_name, method]
            if trait_name == "Default" && method == "default" && !local_default_shadows(node) =>
        {
            true
        },
        [library, module, trait_name, method]
            if matches!(library.as_str(), "std" | "core")
                && module == "default"
                && trait_name == "Default"
                && method == "default" =>
        {
            true
        },
        [type_name, method] if method == "default" => has_standard_default(node, root, type_name),
        _ => false,
    }
}

fn standard_new_path(node: &SyntaxNode, names: &[String], root: &SyntaxNode) -> bool {
    match names {
        [library, module, type_name, method]
            if matches!(library.as_str(), "std" | "alloc")
                && ((module == "vec" && type_name == "Vec")
                    || (module == "string" && type_name == "String"))
                && method == "new" =>
        {
            true
        },
        [library, collections, type_name, method]
            if matches!(library.as_str(), "std" | "alloc")
                && collections == "collections"
                && matches!(
                    type_name.as_str(),
                    "HashMap" | "HashSet" | "BTreeMap" | "BTreeSet"
                )
                && method == "new" =>
        {
            true
        },
        [type_name, method] if method == "new" => {
            let expected = match type_name.as_str() {
                "Vec" => Some(["std", "vec", "Vec"].as_slice()),
                "String" => Some(["std", "string", "String"].as_slice()),
                "HashMap" => Some(["std", "collections", "HashMap"].as_slice()),
                "HashSet" => Some(["std", "collections", "HashSet"].as_slice()),
                "BTreeMap" => Some(["std", "collections", "BTreeMap"].as_slice()),
                "BTreeSet" => Some(["std", "collections", "BTreeSet"].as_slice()),
                _ => None,
            };
            expected.is_some_and(|expected| imported_standard_type(node, type_name, expected))
                || matches!(type_name.as_str(), "Vec" | "String")
                    && !has_named_type(root, type_name)
                || has_local_default_via_new(node, root, type_name)
        },
        _ => false,
    }
}

fn has_local_default_via_new(node: &SyntaxNode, root: &SyntaxNode, type_name: &str) -> bool {
    if !has_named_type(root, type_name) {
        return false;
    }
    root.descendants().filter_map(ast::Impl::cast).any(|implementation| {
        self_type_name(&implementation).as_deref() == Some(type_name)
            && standard_default(&implementation)
            && same_item_scope(node, implementation.syntax())
            && !local_default_shadows(implementation.syntax())
            && implementation.assoc_item_list().is_some_and(|list| {
                let mut items = list.assoc_items();
                let Some(ast::AssocItem::Fn(method)) = items.next() else {
                    return false;
                };
                items.next().is_none()
                    && method.name().is_some_and(|name| name.text() == "default")
                    && method.body().and_then(|body| body.stmt_list()).is_some_and(|body| {
                        body.statements().next().is_none()
                            && body.tail_expr().is_some_and(|expression| {
                                let ast::Expr::CallExpr(call) = expression else {
                                    return false;
                                };
                                let Some(ast::Expr::PathExpr(callee)) = call.expr() else {
                                    return false;
                                };
                                let Some(path) = callee.path() else {
                                    return false;
                                };
                                path_names(&path).is_some_and(|names| {
                                    matches!(names.as_slice(), [owner, method]
                                        if (owner == "Self" || owner == type_name) && method == "new")
                                }) && call.arg_list().is_some_and(|arguments| arguments.args().next().is_none())
                            })
                    })
            })
    })
}

fn has_named_type(root: &SyntaxNode, name: &str) -> bool {
    root.descendants().any(|node| {
        let named = ast::AnyHasName::cast(node.clone());
        named.is_some_and(|item| {
            item.name()
                .is_some_and(|item_name| item_name.text() == name)
        }) && (ast::Struct::can_cast(node.kind())
            || ast::Enum::can_cast(node.kind())
            || ast::Union::can_cast(node.kind())
            || ast::TypeAlias::can_cast(node.kind()))
    })
}

fn imported_standard_type(node: &SyntaxNode, alias: &str, expected: &[&str]) -> bool {
    node.ancestors()
        .filter(|scope| {
            ast::ItemList::can_cast(scope.kind()) || ast::SourceFile::can_cast(scope.kind())
        })
        .any(|scope| {
            scope.children().filter_map(ast::Use::cast).any(|import| {
                import
                    .syntax()
                    .descendants()
                    .filter_map(ast::UseTree::cast)
                    .any(|tree| {
                        if tree.use_tree_list().is_some() || tree.star_token().is_some() {
                            return false;
                        }
                        let Some(path) = tree.path() else {
                            return false;
                        };
                        let Some(names) = path_names(&path) else {
                            return false;
                        };
                        if names
                            .iter()
                            .map(String::as_str)
                            .ne(expected.iter().copied())
                        {
                            return false;
                        }
                        let visible = tree
                            .rename()
                            .and_then(|rename| rename.name())
                            .map(|name| name.text().to_string())
                            .or_else(|| {
                                path.segment()
                                    .and_then(|segment| segment.name_ref())
                                    .map(|name| name.text().to_string())
                            });
                        visible.as_deref() == Some(alias)
                    })
            })
        })
}

fn default_value(node: &SyntaxNode, root: &SyntaxNode, expression: &ast::Expr) -> bool {
    match expression {
        ast::Expr::ParenExpr(paren) => paren
            .expr()
            .is_some_and(|inner| default_value(node, root, &inner)),
        ast::Expr::BlockExpr(block) => block.stmt_list().is_some_and(|list| {
            list.statements().next().is_none()
                && list
                    .tail_expr()
                    .is_some_and(|tail| default_value(node, root, &tail))
        }),
        ast::Expr::Literal(literal) => match literal.kind() {
            ast::LiteralKind::Bool(false) => true,
            ast::LiteralKind::IntNumber(number) => number.value().is_ok_and(|value| value == 0),
            ast::LiteralKind::String(_) => literal.syntax().text() == "\"\"",
            ast::LiteralKind::ByteString(_)
            | ast::LiteralKind::CString(_)
            | ast::LiteralKind::FloatNumber(_)
            | ast::LiteralKind::Char(_)
            | ast::LiteralKind::Byte(_)
            | ast::LiteralKind::Bool(_) => false,
        },
        ast::Expr::PathExpr(path_expression) => path_expression
            .path()
            .and_then(|path| path_names(&path))
            .is_some_and(|names| {
                names.as_slice() == ["None"] || names.as_slice() == ["Option", "None"]
            }),
        ast::Expr::TupleExpr(tuple) => tuple
            .fields()
            .all(|field| default_value(node, root, &field)),
        ast::Expr::ArrayExpr(array) => match array.kind() {
            ast::ArrayExprKind::ElementList(mut elements) => {
                elements.all(|element| default_value(node, root, &element))
            },
            ast::ArrayExprKind::Repeat {
                initializer: Some(initializer),
                repeat: Some(repeat),
            } => {
                matches!(repeat, ast::Expr::Literal(literal)
                    if matches!(literal.kind(), ast::LiteralKind::IntNumber(number)
                        if number.value().is_ok_and(|value| value <= 32)))
                    && default_value(node, root, &initializer)
            },
            ast::ArrayExprKind::Repeat { .. } => false,
        },
        ast::Expr::RefExpr(reference) => {
            reference.mut_token().is_none()
                && reference
                    .expr()
                    .is_some_and(|inner| default_value(node, root, &inner))
        },
        ast::Expr::RecordExpr(record) => record.record_expr_field_list().is_some_and(|fields| {
            fields.dotdot_token().is_none()
                && fields.fields().all(|field| {
                    field
                        .expr()
                        .is_some_and(|value| default_value(node, root, &value))
                })
        }),
        ast::Expr::CallExpr(call) => {
            let Some(callee) = call.expr() else {
                return false;
            };
            let ast::Expr::PathExpr(path_expression) = callee else {
                return false;
            };
            let Some(path) = path_expression.path() else {
                return false;
            };
            let Some(names) = path_names(&path) else {
                return false;
            };
            call.arg_list()
                .is_some_and(|arguments| arguments.args().next().is_none())
                && (default_path(node, &names, root) || standard_new_path(node, &names, root))
        },
        ast::Expr::MacroExpr(macro_expression) => {
            let Some(call) = macro_expression.macro_call() else {
                return false;
            };
            let Some(path) = call.path() else {
                return false;
            };
            let Some(names) = path_names(&path) else {
                return false;
            };
            let Some(tree) = call.token_tree() else {
                return false;
            };
            let Some(name) = names.last() else {
                return false;
            };
            (names.as_slice() == ["vec"]
                && !vec_macro_is_shadowed(node, root)
                && tree.syntax().text() == "[]")
                || macro_expands_to_zero(node, root, name, &tree)
        },
        ast::Expr::AsmExpr(_)
        | ast::Expr::AwaitExpr(_)
        | ast::Expr::BecomeExpr(_)
        | ast::Expr::BinExpr(_)
        | ast::Expr::BreakExpr(_)
        | ast::Expr::CastExpr(_)
        | ast::Expr::CfgPredExpr(_)
        | ast::Expr::ClosureExpr(_)
        | ast::Expr::ContinueExpr(_)
        | ast::Expr::FieldExpr(_)
        | ast::Expr::ForExpr(_)
        | ast::Expr::FormatArgsExpr(_)
        | ast::Expr::IfExpr(_)
        | ast::Expr::IncludeBytesExpr(_)
        | ast::Expr::IndexExpr(_)
        | ast::Expr::LetExpr(_)
        | ast::Expr::LoopExpr(_)
        | ast::Expr::MatchExpr(_)
        | ast::Expr::MethodCallExpr(_)
        | ast::Expr::OffsetOfExpr(_)
        | ast::Expr::PrefixExpr(_)
        | ast::Expr::RangeExpr(_)
        | ast::Expr::ReturnExpr(_)
        | ast::Expr::TryExpr(_)
        | ast::Expr::UnderscoreExpr(_)
        | ast::Expr::WhileExpr(_)
        | ast::Expr::YeetExpr(_)
        | ast::Expr::YieldExpr(_) => false,
    }
}

fn macro_expands_to_zero(
    node: &SyntaxNode,
    root: &SyntaxNode,
    name: &str,
    call_tree: &ast::TokenTree,
) -> bool {
    if !call_tree.syntax().descendants_with_tokens().all(|element| {
        element
            .as_token()
            .is_none_or(|token| token.kind().is_trivia())
            || element.as_token().is_some_and(|token| token.text() == "(")
            || element.as_token().is_some_and(|token| token.text() == ")")
    }) || call_tree.syntax().text() != "()"
    {
        return false;
    }
    root.descendants().filter_map(ast::MacroRules::cast).any(|definition| {
        definition.name().is_some_and(|macro_name| macro_name.text() == name)
            && root
                .descendants()
                .filter_map(ast::MacroRules::cast)
                .filter(|candidate| {
                    candidate
                        .name()
                        .is_some_and(|macro_name| macro_name.text() == name)
                })
                .count()
                == 1
            && same_item_scope(node, definition.syntax())
            && definition.syntax().text_range().start() < node.text_range().start()
            && !macro_name_is_imported(node, name)
            && definition.token_tree().is_some_and(|rules| {
                let mut parts = rules
                    .syntax()
                    .children_with_tokens()
                    .filter(|element| {
                        !element
                            .as_token()
                            .is_some_and(|token| token.kind().is_trivia())
                    })
                    .peekable();
                let Some(NodeOrToken::Node(matcher)) = parts.next() else {
                    return false;
                };
                let Some(arrow) = parts.next() else {
                    return false;
                };
                let direct_arrow = arrow.as_token().is_some_and(|token| token.text() == "=>");
                let split_arrow = arrow.as_token().is_some_and(|token| token.text() == "=")
                    && parts
                        .peek()
                        .is_some_and(|next| next.as_token().is_some_and(|token| token.text() == ">"));
                if !direct_arrow && !split_arrow {
                    return false;
                }
                if split_arrow && parts.next().is_none() {
                    return false;
                }
                let Some(NodeOrToken::Node(transcriber)) = parts.next() else {
                    return false;
                };
                let matcher_tokens = matcher
                    .descendants_with_tokens()
                    .filter_map(NodeOrToken::into_token)
                    .filter(|token| !token.kind().is_trivia())
                    .map(|token| token.text().to_string())
                    .collect::<Vec<_>>();
                let result_tokens = transcriber
                    .descendants_with_tokens()
                    .filter_map(NodeOrToken::into_token)
                    .filter(|token| !token.kind().is_trivia())
                    .map(|token| token.text().to_string())
                    .collect::<Vec<_>>();
                matches!(matcher_tokens.as_slice(), [open, close] if open == "(" && close == ")")
                    && matches!(result_tokens.as_slice(), [open, zero, close]
                        if open == "{" && zero == "0" && close == "}")
            })
    })
}

fn macro_name_is_imported(node: &SyntaxNode, name: &str) -> bool {
    node.ancestors()
        .filter(|scope| {
            ast::ItemList::can_cast(scope.kind()) || ast::SourceFile::can_cast(scope.kind())
        })
        .any(|scope| {
            scope.children().filter_map(ast::Use::cast).any(|import| {
                import
                    .syntax()
                    .descendants()
                    .filter_map(ast::UseTree::cast)
                    .any(|tree| {
                        tree.star_token().is_some()
                            || tree
                                .rename()
                                .and_then(|rename| rename.name())
                                .is_some_and(|imported| imported.text() == name)
                            || tree
                                .path()
                                .and_then(|path| path.segment())
                                .and_then(|segment| segment.name_ref())
                                .is_some_and(|imported| imported.text() == name)
                    })
            })
        })
}

fn has_derive_const_feature(root: &SyntaxNode) -> bool {
    root.children().filter_map(ast::Attr::cast).any(|attribute| {
        attribute.as_simple_call().is_some_and(|(name, arguments)| {
            name == "feature"
                && crate::attribute_arguments::split(&arguments).any(|argument| {
                    matches!(argument.as_slice(), [NodeOrToken::Token(token)] if token.text() == "derive_const")
                })
        })
    })
}

fn has_doc_comment(node: &SyntaxNode) -> bool {
    ast::AnyHasAttrs::cast(node.clone()).is_some_and(|owner| {
        ast::attrs_with_doc_including_inner(&owner)
            .any(|attribute| matches!(attribute, ast::AnyAttr::DocComment(_)))
    })
}

fn vec_macro_is_shadowed(node: &SyntaxNode, root: &SyntaxNode) -> bool {
    let Some(scope) = node.ancestors().find(|ancestor| {
        ast::ItemList::can_cast(ancestor.kind()) || ast::SourceFile::can_cast(ancestor.kind())
    }) else {
        return true;
    };
    scope.descendants().any(|descendant| {
        ast::MacroRules::cast(descendant.clone())
            .and_then(|definition| definition.name())
            .is_some_and(|name| name.text() == "vec")
    }) || scope.children().filter_map(ast::Use::cast).any(|import| {
        import
            .syntax()
            .descendants()
            .filter_map(ast::UseTree::cast)
            .any(|tree| {
                let imported_name = tree
                    .rename()
                    .and_then(|rename| rename.name())
                    .map(|name| name.text().to_string())
                    .or_else(|| {
                        tree.path()
                            .and_then(|path| path.segment())
                            .and_then(|segment| segment.name_ref())
                            .map(|name| name.text().to_string())
                    });
                imported_name.as_deref() == Some("vec") || tree.star_token().is_some()
            })
    }) || root
        .descendants()
        .filter_map(ast::MacroRules::cast)
        .any(|definition| definition.name().is_some_and(|name| name.text() == "vec"))
}

fn body_value(method: &ast::Fn, node: &SyntaxNode, root: &SyntaxNode) -> Option<ast::Expr> {
    let body = method.body()?;
    let list = body.stmt_list()?;
    if list.statements().next().is_some() {
        return None;
    }
    let value = list.tail_expr()?;
    default_constructor(node, root, &value)
}

fn default_constructor(
    node: &SyntaxNode,
    root: &SyntaxNode,
    expression: &ast::Expr,
) -> Option<ast::Expr> {
    let expression = match expression {
        ast::Expr::ParenExpr(paren) => return default_constructor(node, root, &paren.expr()?),
        ast::Expr::BlockExpr(block) => {
            let list = block.stmt_list()?;
            if list.statements().next().is_some() {
                return None;
            }
            return default_constructor(node, root, &list.tail_expr()?);
        },
        expression @ (ast::Expr::ArrayExpr(_)
        | ast::Expr::AsmExpr(_)
        | ast::Expr::AwaitExpr(_)
        | ast::Expr::BecomeExpr(_)
        | ast::Expr::BinExpr(_)
        | ast::Expr::BreakExpr(_)
        | ast::Expr::CallExpr(_)
        | ast::Expr::CastExpr(_)
        | ast::Expr::CfgPredExpr(_)
        | ast::Expr::ClosureExpr(_)
        | ast::Expr::ContinueExpr(_)
        | ast::Expr::FieldExpr(_)
        | ast::Expr::ForExpr(_)
        | ast::Expr::FormatArgsExpr(_)
        | ast::Expr::IfExpr(_)
        | ast::Expr::IncludeBytesExpr(_)
        | ast::Expr::IndexExpr(_)
        | ast::Expr::LetExpr(_)
        | ast::Expr::Literal(_)
        | ast::Expr::LoopExpr(_)
        | ast::Expr::MacroExpr(_)
        | ast::Expr::MatchExpr(_)
        | ast::Expr::MethodCallExpr(_)
        | ast::Expr::OffsetOfExpr(_)
        | ast::Expr::PathExpr(_)
        | ast::Expr::PrefixExpr(_)
        | ast::Expr::RangeExpr(_)
        | ast::Expr::RecordExpr(_)
        | ast::Expr::RefExpr(_)
        | ast::Expr::ReturnExpr(_)
        | ast::Expr::TryExpr(_)
        | ast::Expr::TupleExpr(_)
        | ast::Expr::UnderscoreExpr(_)
        | ast::Expr::WhileExpr(_)
        | ast::Expr::YeetExpr(_)
        | ast::Expr::YieldExpr(_)) => expression,
    };
    let implementation = node.ancestors().find_map(ast::Impl::cast)?;
    if implementation
        .syntax()
        .children_with_tokens()
        .any(|element| {
            element
                .as_token()
                .is_some_and(|token| token.text() == "const")
        })
        && !has_derive_const_feature(root)
    {
        return None;
    }
    let type_name = self_type_name(&implementation)?;
    if has_type_or_const_parameters(root, &type_name) {
        return None;
    }
    match expression {
        ast::Expr::RecordExpr(record) => {
            let names = path_names(&record.path()?)?;
            if !matches!(names.as_slice(), [name] if name == "Self" || name == &type_name) {
                return None;
            }
            let fields = record.record_expr_field_list()?;
            if fields.dotdot_token().is_some()
                || !fields.fields().all(|field| {
                    field
                        .expr()
                        .is_some_and(|value| default_value(node, root, &value))
                })
            {
                return None;
            }
            Some(ast::Expr::RecordExpr(record.clone()))
        },
        ast::Expr::CallExpr(call) => {
            let ast::Expr::PathExpr(path_expression) = call.expr()? else {
                return None;
            };
            let names = path_names(&path_expression.path()?)?;
            if !matches!(names.as_slice(), [name] if name == "Self" || name == &type_name)
                || !call
                    .arg_list()?
                    .args()
                    .all(|argument| default_value(node, root, &argument))
            {
                return None;
            }
            Some(ast::Expr::CallExpr(call.clone()))
        },
        ast::Expr::PathExpr(path_expression) => {
            let names = path_names(&path_expression.path()?)?;
            if enum_default_variant(root, &type_name, &names) {
                Some(expression.clone())
            } else {
                None
            }
        },
        ast::Expr::ArrayExpr(_)
        | ast::Expr::AsmExpr(_)
        | ast::Expr::AwaitExpr(_)
        | ast::Expr::BecomeExpr(_)
        | ast::Expr::BinExpr(_)
        | ast::Expr::BlockExpr(_)
        | ast::Expr::BreakExpr(_)
        | ast::Expr::CastExpr(_)
        | ast::Expr::CfgPredExpr(_)
        | ast::Expr::ClosureExpr(_)
        | ast::Expr::ContinueExpr(_)
        | ast::Expr::FieldExpr(_)
        | ast::Expr::ForExpr(_)
        | ast::Expr::FormatArgsExpr(_)
        | ast::Expr::IfExpr(_)
        | ast::Expr::IncludeBytesExpr(_)
        | ast::Expr::IndexExpr(_)
        | ast::Expr::LetExpr(_)
        | ast::Expr::Literal(_)
        | ast::Expr::LoopExpr(_)
        | ast::Expr::MacroExpr(_)
        | ast::Expr::MatchExpr(_)
        | ast::Expr::MethodCallExpr(_)
        | ast::Expr::OffsetOfExpr(_)
        | ast::Expr::ParenExpr(_)
        | ast::Expr::PrefixExpr(_)
        | ast::Expr::RangeExpr(_)
        | ast::Expr::RefExpr(_)
        | ast::Expr::ReturnExpr(_)
        | ast::Expr::TryExpr(_)
        | ast::Expr::TupleExpr(_)
        | ast::Expr::UnderscoreExpr(_)
        | ast::Expr::WhileExpr(_)
        | ast::Expr::YeetExpr(_)
        | ast::Expr::YieldExpr(_) => None,
    }
}

fn enum_default_variant(root: &SyntaxNode, type_name: &str, names: &[String]) -> bool {
    let [owner, variant_name] = names else {
        return false;
    };
    if owner != "Self" && owner != type_name {
        return false;
    }
    root.descendants().filter_map(ast::Enum::cast).any(|item| {
        item.name().is_some_and(|name| name.text() == type_name)
            && item.variant_list().is_some_and(|list| {
                list.variants().any(|variant| {
                    variant
                        .name()
                        .is_some_and(|name| name.text() == variant_name)
                        && variant.field_list().is_none()
                        && !variant.attrs().any(|attribute| {
                            attribute.simple_name().as_deref() == Some("non_exhaustive")
                        })
                })
            })
    })
}

fn local_default_shadows(node: &SyntaxNode) -> bool {
    let Some(scope) = node.ancestors().find(|ancestor| {
        ast::ItemList::can_cast(ancestor.kind()) || ast::SourceFile::can_cast(ancestor.kind())
    }) else {
        return true;
    };
    scope.children().any(|child| {
        if ast::Trait::cast(child.clone())
            .and_then(|item| item.name())
            .is_some_and(|name| name.text() == "Default")
        {
            return true;
        }
        let Some(import) = ast::Use::cast(child) else {
            return false;
        };
        import
            .syntax()
            .descendants()
            .filter_map(ast::UseTree::cast)
            .any(|tree| {
                if tree.star_token().is_some() {
                    return true;
                }
                let imported = if let Some(rename) = tree.rename() {
                    rename.name().is_some_and(|name| name.text() == "Default")
                } else {
                    tree.path()
                        .and_then(|path| path.segment())
                        .and_then(|segment| segment.name_ref())
                        .is_some_and(|name| name.text() == "Default")
                };
                if !imported {
                    return false;
                }
                let path = tree
                    .path()
                    .map_or_default(|path| path.syntax().text().to_string());
                !matches!(
                    path.as_str(),
                    "std::default::Default" | "core::default::Default"
                )
            })
    })
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let implementation = ast::Impl::cast(node.clone())?;
    if !standard_default(&implementation) {
        return None;
    }
    if local_default_shadows(node) {
        return None;
    }
    let list = implementation.assoc_item_list()?;
    if list.assoc_items().count() != 1 {
        return None;
    }
    let ast::AssocItem::Fn(method) = list.assoc_items().next()? else {
        return None;
    };
    if method.name()?.text() != "default" {
        return None;
    }
    if has_doc_comment(node)
        || method.attrs().next().is_some()
        || has_doc_comment(method.syntax())
    {
        return None;
    }
    let root = node.ancestors().last()?;
    let value = body_value(&method, node, &root)?;
    let enum_default = matches!(value, ast::Expr::PathExpr(_));
    if implementation.attrs().next().is_some()
        && (!enum_default || enum_msrv(node).is_none_or(|version| version.is_none()))
    {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(node)?,
        message: "this implementation can be derived",
    })
}

#[must_use]
pub fn enum_msrv(node: &SyntaxNode) -> Option<Option<(u32, u32)>> {
    let implementation = ast::Impl::cast(node.clone())?;
    let root = node.ancestors().last()?;
    let method = implementation.assoc_item_list()?.assoc_items().next()?;
    let ast::AssocItem::Fn(method) = method else {
        return None;
    };
    let value = body_value(&method, node, &root)?;
    if !matches!(value, ast::Expr::PathExpr(_)) {
        return None;
    }
    let mut attributes = implementation.attrs();
    let Some(attribute) = attributes.next() else {
        return Some(None);
    };
    if attributes.next().is_some() {
        return None;
    }
    let ast::Meta::KeyValueMeta(meta) = attribute.meta()? else {
        return None;
    };
    if !meta.path().is_some_and(|path| {
        path.segment().and_then(|segment| segment.name_ref()).is_some_and(|name| name.text() == "msrv")
            && path.qualifier().and_then(|path| path.as_single_name_ref()).is_some_and(|name| name.text() == "clippy")
    }) {
        return None;
    }
    let ast::Expr::Literal(literal) = meta.expr()? else {
        return None;
    };
    let ast::LiteralKind::String(value) = literal.kind() else {
        return None;
    };
    let value = value.text().strip_prefix('"')?.strip_suffix('"')?;
    let mut parts = value.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    if let Some(patch) = parts.next() {
        patch.parse::<u32>().ok()?;
    }
    parts.next().is_none().then_some(Some((major, minor)))
}

#[cfg(test)]
#[path = "tests/derivable_impls.rs"]
mod tests;
