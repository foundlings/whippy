use ra_ap_syntax::{AstNode, TextRange, ast, ast::{HasAttrs, HasGenericParams, HasVisibility}};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::missing_const_for_fn",
    groups: &["clippy::nursery"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    pub insertion: TextRange,
}

#[derive(Clone, Copy)]
enum ConstBody {
    Empty,
    IntegerLiteral,
    ReturnedLiteralBinding,
    ReturnedParameter,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        if !crate::written_msrv::supports_at(node, (1, 46))
            || function.const_token().is_some()
            || function.abi().is_some()
            || function.async_token().is_some()
            || function.body().is_none()
            || has_excluded_ancestor(node)
            || has_test_attribute(&function)
            || has_procedural_macro_attribute(&function)
            || !simple_generics(&function)
        {
            return None;
        }
        let parameters = function
            .param_list()?
            .params()
            .collect::<Vec<_>>();
        let body = function.body()?;
        let statements = body.stmt_list()?;
        let tail = statements.tail_expr();
        let body_kind = match (statements.statements().next(), tail) {
            (None, None) => ConstBody::Empty,
            (None, Some(ast::Expr::Literal(literal)))
                if matches!(literal.kind(), ast::LiteralKind::IntNumber(_)) =>
            {
                ConstBody::IntegerLiteral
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
                let returned_name = path.path()?.segment()?.name_ref()?;
                if binding_name.text() != returned_name.text() {
                    return None;
                }
                if statements.statements().count() != 1 {
                    return None;
                }
                ConstBody::ReturnedLiteralBinding
            },
            (None, Some(ast::Expr::PathExpr(path))) if parameters.len() == 1 => {
                let parameter_name = parameters
                    .first()?
                    .pat()
                    .and_then(|pattern| ast::IdentPat::cast(pattern.syntax().clone()))?
                    .name()?;
                let returned_name = path.path()?.segment()?.name_ref()?;
                if parameter_name.text() != returned_name.text() {
                    return None;
                }
                ConstBody::ReturnedParameter
            },
            _ => return None,
        };
        let _proof = body_kind;
        let insertion = function
            .visibility()
            .map_or_else(|| TextRange::empty(node.text_range().start()), |visibility| {
                TextRange::empty(visibility.syntax().text_range().end())
            });
        Some(Self {
            range: node.text_range(),
            insertion,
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

fn has_test_attribute(function: &ast::Fn) -> bool {
    function.attrs().any(|attribute| {
        let text = attribute.syntax().text().to_string();
        text.contains("test") || text.contains("bench")
    })
}

fn has_procedural_macro_attribute(function: &ast::Fn) -> bool {
    function.attrs().any(|attribute| {
        attribute
            .syntax()
            .text()
            .to_string()
            .contains("proc_macro")
    })
}

fn has_excluded_ancestor(node: &ra_ap_syntax::SyntaxNode) -> bool {
    node.ancestors().any(|ancestor| {
        ast::Trait::can_cast(ancestor.kind())
            || ast::Impl::can_cast(ancestor.kind())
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
