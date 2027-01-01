use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxNode, TextRange,
    ast::{self, HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::default_constructed_unit_structs",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

fn unit_names(root: &SyntaxNode) -> Vec<String> {
    root.descendants()
        .filter_map(ast::Struct::cast)
        .filter(|item| item.field_list().is_none())
        .filter(|item| {
            if item.attrs().any(|attribute| {
                attribute.simple_name().as_deref() == Some("non_exhaustive")
            }) {
                return false;
            }
            item.attrs().any(|attribute| {
                attribute.as_simple_call().is_some_and(|(name, arguments)| {
                    name == "derive"
                        && crate::attribute_arguments::split(&arguments).any(|argument| {
                            matches!(argument.as_slice(), [NodeOrToken::Token(token)] if token.text() == "Default")
                        })
                })
            })
        })
        .filter_map(|item| item.name())
        .filter_map(|name| name.ident_token())
        .map(|name| crate::identifier(&name).to_owned())
        .collect()
}

fn path_names(path: &ast::Path) -> Option<Vec<String>> {
    let mut names = Vec::new();
    let mut current = Some(path.clone());
    while let Some(path) = current {
        names.push(path.segment()?.name_ref()?.text().to_string());
        current = path.qualifier();
    }
    names.reverse();
    Some(names)
}

fn is_standard_phantom_data_path(names: &[String]) -> bool {
    matches!(
        names,
        [library, marker, phantom, default]
            if matches!(library.as_str(), "std" | "core")
                && marker == "marker"
                && phantom == "PhantomData"
                && default == "default"
    )
}

fn imported_phantom_data(node: &SyntaxNode, alias: &str) -> bool {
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
                        if !matches!(
                            path_names(&path).as_deref(),
                            Some([library, marker, phantom])
                                if matches!(library.as_str(), "std" | "core")
                                    && marker == "marker"
                                    && phantom == "PhantomData"
                        ) {
                            return false;
                        }
                        let visible_name = tree
                            .rename()
                            .and_then(|rename| rename.name())
                            .map(|name| name.text().to_string())
                            .or_else(|| {
                                path.segment()
                                    .and_then(|segment| segment.name_ref())
                                    .map(|name| name.text().to_string())
                            });
                        visible_name.as_deref() == Some(alias)
                    })
            })
        })
}

fn has_inherent_default(root: &SyntaxNode, type_name: &str) -> bool {
    root.descendants()
        .filter_map(ast::Impl::cast)
        .any(|implementation| {
            implementation.trait_().is_none()
                && implementation
                    .self_ty()
                    .is_some_and(|ty| ty.syntax().text().to_string().trim() == type_name)
                && implementation.assoc_item_list().is_some_and(|list| {
                    list.assoc_items().any(|item| match item {
                        ast::AssocItem::Fn(function) => {
                            function.name().is_some_and(|name| name.text() == "default")
                        },
                        ast::AssocItem::Const(_)
                        | ast::AssocItem::MacroCall(_)
                        | ast::AssocItem::TypeAlias(_) => false,
                    })
                })
        })
}

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let call = ast::CallExpr::cast(node.clone())?;
    if qualified_removals(node).is_some() {
        let root = node.ancestors().last()?;
        let names = qualified_unit_name(&call)?;
        if unit_names(&root).iter().any(|name| name == &names)
            && !has_inherent_default(&root, &names)
            && !is_shadowed_type(&root, node, &names)
        {
            return Some(Candidate {
                lint: &LINT,
                range: call.syntax().text_range(),
                message: "use of `default` to create a unit struct",
            });
        }
    }
    let callee = call.expr()?;
    let names = match &callee {
        ast::Expr::PathExpr(path_expression) => path_names(&path_expression.path()?)?,
        ast::Expr::ArrayExpr(_)
        | ast::Expr::AsmExpr(_)
        | ast::Expr::AwaitExpr(_)
        | ast::Expr::BecomeExpr(_)
        | ast::Expr::BinExpr(_)
        | ast::Expr::BlockExpr(_)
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
        | ast::Expr::ParenExpr(_)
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
        | ast::Expr::YieldExpr(_) => {
            let text = callee.syntax().text().to_string();
            let target = text.strip_prefix('<')?.strip_suffix(">::default")?;
            vec![target.to_owned(), "default".to_owned()]
        },
    };
    if names.last().map(String::as_str) != Some("default") {
        return None;
    }
    let target = names.get(names.len().checked_sub(2)?)?.as_str();
    let root = node.ancestors().last()?;
    let units = unit_names(&root);
    if units.is_empty() {
        return None;
    }
    if is_standard_phantom_data_path(&names)
        || names.len() == 2 && imported_phantom_data(node, target)
    {
        return Some(Candidate {
            lint: &LINT,
            range: call.syntax().text_range(),
            message: "use of `default` to create a unit struct",
        });
    }
    if names.len() != 2 {
        return None;
    }
    let type_name = if target == "Self" {
        node.ancestors()
            .filter_map(ast::Impl::cast)
            .find_map(|implementation| {
                implementation
                    .self_ty()
                    .map(|ty| ty.syntax().text().to_string())
            })?
    } else {
        target.to_owned()
    };
    let type_name = type_name.trim();
    if !units.iter().any(|name| name == type_name) || has_inherent_default(&root, type_name) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: call.syntax().text_range(),
        message: "use of `default` to create a unit struct",
    })
}

fn qualified_unit_name(call: &ast::CallExpr) -> Option<String> {
    let path = match call.expr()? {
        ast::Expr::PathExpr(path) => path.path()?,
        _ => return None,
    };
    let tokens = path
        .syntax()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
        .map(|token| token.text().to_owned())
        .collect::<Vec<_>>();
    match tokens.as_slice() {
        [open, name, close, separator, default]
            if open == "<"
                && close == ">"
                && separator == "::"
                && default == "default"
                && name != "_" => Some(name.clone()),
        [open, name, close, colon_a, colon_b, default]
            if open == "<"
                && close == ">"
                && colon_a == ":"
                && colon_b == ":"
                && default == "default"
                && name != "_" => Some(name.clone()),
        _ => None,
    }
}

/// Returns the `<` and `>::default()` spans in a directly written unit call.
#[must_use]
pub fn qualified_removals(node: &SyntaxNode) -> Option<[TextRange; 2]> {
    let call = ast::CallExpr::cast(node.clone())?;
    let path = match call.expr()? {
        ast::Expr::PathExpr(path) => path.path()?,
        _ => return None,
    };
    let tokens = path
        .syntax()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
        .collect::<Vec<_>>();
    let (open, close) = match tokens.as_slice() {
        [open, name, close, separator, default]
            if open.text() == "<"
                && name.text() != "_"
                && close.text() == ">"
                && separator.text() == "::"
                && default.text() == "default" => (open, close),
        [open, name, close, colon_a, colon_b, default]
            if open.text() == "<"
                && name.text() != "_"
                && close.text() == ">"
                && colon_a.text() == ":"
                && colon_b.text() == ":"
                && default.text() == "default" => (open, close),
        _ => return None,
    };
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    Some([
        open.text_range(),
        TextRange::new(close.text_range().start(), call.syntax().text_range().end()),
    ])
}

fn is_shadowed_type(root: &SyntaxNode, node: &SyntaxNode, type_name: &str) -> bool {
    let Some(call_scope) = node.ancestors().find(|ancestor| {
        ast::ItemList::can_cast(ancestor.kind()) || ast::SourceFile::can_cast(ancestor.kind())
    }) else {
        return true;
    };
    call_scope
        .descendants()
        .filter_map(ast::Struct::cast)
        .filter(|item| item.name().is_some_and(|name| name.text() == type_name))
        .count()
        > 1
}

#[cfg(test)]
#[path = "tests/default_constructed_unit_structs.rs"]
mod tests;
