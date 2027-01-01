use ra_ap_syntax::{
    AstNode, SyntaxNode, ast,
    ast::{HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, Origin, Owner, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::nonnull_unchecked_on_box_ptr",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

/// Finds a direct nested conversion and asks the worker to resolve both functions.
#[derive(Clone, Copy)]
pub struct Site {
    pub range: ra_ap_syntax::TextRange,
    outer: Ask,
    inner: Ask,
}

impl Site {
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !crate::msrv::supports_at(node, (1, 99)) {
            return None;
        }
        let outer = ast::CallExpr::cast(node.clone())?;
        let name = path_name(outer.expr()?)?;
        if name != "new_unchecked" {
            return None;
        }
        let arguments = outer.arg_list()?.args().collect::<Vec<_>>();
        let [argument] = arguments.as_slice() else {
            return None;
        };
        let inner = ast::CallExpr::cast(argument.syntax().clone())?;
        if path_name(inner.expr()?)? != "into_raw" || inner.arg_list()?.args().count() != 1 {
            return None;
        }
        let unsafe_argument = argument_has_unsafe_operation(node, argument);
        let range = node
            .ancestors()
            .find_map(ast::BlockExpr::cast)
            .filter(|block| {
                !unsafe_argument
                    && block.unsafe_token().is_some()
                    && block
                        .stmt_list()
                        .is_none_or(|statements| statements.statements().next().is_none())
                    && block
                        .stmt_list()
                        .and_then(|statements| statements.tail_expr())
                        .is_some_and(|tail| tail.syntax().text_range() == node.text_range())
            })
            .and_then(|block| block.unsafe_token())
            .map_or_else(|| node.text_range(), |token| token.text_range());
        Some(Self {
            range,
            outer: crate::range_context::ask(node.text_range(), Want::Definition),
            inner: crate::range_context::ask(inner.syntax().text_range(), Want::Definition),
        })
    }

    pub fn asks(self) -> [Ask; 2] {
        [self.outer, self.inner]
    }

    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let standard_outer = matches!(facts.definition(self.outer.span), Some(Definition::Method {
        owner: Owner::Inherent { origin: Origin::Builtin, path }, name
    }) if name == "new_unchecked" && path == "ptr::non_null::NonNull");
        let standard_inner = matches!(facts.definition(self.inner.span), Some(Definition::Method {
        owner: Owner::Inherent { origin: Origin::Builtin, path }, name
    }) if name == "into_raw" && path == "boxed::Box");
        (standard_outer && standard_inner).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "use of `NonNull::new_unchecked` with `Box::into_raw`",
        })
    }
}

fn argument_has_unsafe_operation(node: &SyntaxNode, argument: &ast::Expr) -> bool {
    let Some(root) = node.ancestors().last() else {
        return false;
    };
    argument
        .syntax()
        .descendants()
        .filter_map(ast::CallExpr::cast)
        .any(|call| {
            if inside_unsafe_block(call.syntax(), argument.syntax()) {
                return false;
            }
            let Some(callee) = call.expr() else {
                return false;
            };
            let ast::Expr::PathExpr(path) = &callee else {
                return false;
            };
            let path_text = path.syntax().text().to_string();
            if path_text == "std::num::NonZeroI32::new_unchecked" {
                return true;
            }
            let Some(name) = path.path().and_then(|path| path.as_single_name_ref()) else {
                return false;
            };
            let mut matching_functions =
                root.descendants()
                    .filter_map(ast::Fn::cast)
                    .filter(|function| {
                        function
                            .name()
                            .is_some_and(|function_name| function_name.text() == name.text())
                    });
            matching_functions.next().is_some_and(|function| {
                function.unsafe_token().is_some() && matching_functions.next().is_none()
            })
        })
}

fn inside_unsafe_block(node: &SyntaxNode, boundary: &SyntaxNode) -> bool {
    let range = boundary.text_range();
    node.ancestors()
        .skip(1)
        .take_while(|ancestor| range.contains_range(ancestor.text_range()))
        .filter_map(ast::BlockExpr::cast)
        .any(|block| block.unsafe_token().is_some())
}

fn path_name(expression: ast::Expr) -> Option<String> {
    let ast::Expr::PathExpr(path) = expression else {
        return None;
    };
    Some(path.path()?.segment()?.name_ref()?.text().to_owned())
}


/// A local declarative identity macro around a standard NonNull conversion.
#[derive(Clone, Copy)]
pub struct MacroSite {
    pub range: ra_ap_syntax::TextRange,
    ask: Ask,
}

impl MacroSite {
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MacroCall::cast(node.clone())?;
        let block = call.syntax().ancestors().find_map(ast::BlockExpr::cast)
            .filter(|block| block.unsafe_token().is_some())
            .or_else(|| call.syntax().descendants().find_map(ast::BlockExpr::cast)
                .filter(|block| block.unsafe_token().is_some()))?;
        let token = block.unsafe_token()?;
        let range = ra_ap_syntax::TextRange::new(token.text_range().start(), block.syntax().text_range().end());
        Some(Self {
            range,
            ask: crate::range_context::ask(call.syntax().text_range(), Want::NonNullIdentity),
        })
    }

    pub fn ask(self) -> Ask { self.ask }

    pub fn check(self, facts: &Facts) -> Option<(Candidate, String)> {
        let replacement = facts.listed_for(self.ask)?.to_owned();
        Some((Candidate {
            lint: &LINT,
            range: self.range,
            message: "use of `NonNull::new_unchecked` with `Box::into_raw`",
        }, replacement))
    }
}

#[path = "tests/nonnull_unchecked_on_box_ptr.rs"]
#[cfg(test)]
mod tests;
