use ra_ap_syntax::ast::HasName as _;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, Origin, Owner, Want};
use whippy_levels::{Level, Lint};
use crate::synchronization_types::{MUTEX_TYPES, is_builtin_type_in, span};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::mut_mutex_lock",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    receiver: TextRange,
    mutable_reference: bool,
    arc_get_mut: Option<TextRange>,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "lock" {
            return None;
        }
        let receiver = call.receiver()?;
        let mutable_reference = mutable_receiver(node, &receiver);
        let arc_get_mut = local_arc_get_mut(node, &receiver);
        Some(Self {
            range: call.name_ref()?.syntax().text_range(),
            receiver: receiver.syntax().text_range(),
            mutable_reference,
            arc_get_mut,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: span(self.receiver),
            want: Want::Type,
        }
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        std::iter::once(self.question()).chain(self.arc_get_mut.map(|range| Ask {
            span: span(range),
            want: Want::Definition,
        }))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let arc_returns_mutable_reference = self.arc_get_mut.is_some_and(|range| {
            matches!(
                facts.definition(span(range)),
                Some(Definition::Method {
                    owner: Owner::Inherent {
                        origin: Origin::Builtin,
                        path,
                    },
                    name,
                }) if path == "sync::Arc" && name == "get_mut"
            )
        });
        ((self.mutable_reference || arc_returns_mutable_reference)
            && is_builtin_type_in(facts, self.receiver, MUTEX_TYPES))
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "calling `&mut Mutex::lock` unnecessarily locks an exclusive (mutable) reference",
        })
    }
}

fn mutable_receiver(node: &SyntaxNode, receiver: &ast::Expr) -> bool {
    if let Some(mutable) = final_reference_mutability(receiver) {
        return mutable;
    }
    let ast::Expr::PathExpr(path) = receiver else {
        return false;
    };
    let Some(name) = path.path().and_then(|path| path.as_single_name_ref()) else {
        return false;
    };
    if let Some(local) = local_binding(node, name.text()) {
        return local
            .initializer()
            .and_then(|value| final_reference_mutability(&value))
            == Some(true);
    }
    node.ancestors()
        .find_map(ast::Fn::cast)
        .is_some_and(|function| {
            function
                .syntax()
                .descendants()
                .filter_map(ast::Param::cast)
                .any(|parameter| {
                    matches!(parameter.pat(), Some(ast::Pat::IdentPat(binding))
                        if binding.name().is_some_and(|binding_name| binding_name.text() == name.text()))
                        && parameter
                            .ty()
                            .and_then(|ty| final_type_reference_mutability(&ty))
                            == Some(true)
                })
        })
}

fn local_arc_get_mut(node: &SyntaxNode, receiver: &ast::Expr) -> Option<TextRange> {
    let ast::Expr::PathExpr(path) = receiver else {
        return None;
    };
    let name = path.path()?.as_single_name_ref()?;
    let local = local_binding(node, name.text())?;
    local
        .initializer()?
        .syntax()
        .descendants()
        .filter_map(ast::CallExpr::cast)
        .find(|call| {
            call.expr()
                .and_then(|callee| ast::PathExpr::cast(callee.syntax().clone()))
                .and_then(|callee| callee.path())
                .and_then(|path| path.as_single_name_ref())
                .is_some_and(|name| name.text() == "get_mut")
        })
        .map(|call| call.syntax().text_range())
}

fn local_binding(node: &SyntaxNode, name: &str) -> Option<ast::LetStmt> {
    let list = node.ancestors().find_map(ast::StmtList::cast)?;
    list.syntax()
        .descendants()
        .filter_map(ast::LetStmt::cast)
        .filter(|local| local.syntax().text_range().end() < node.text_range().start())
        .filter(|local| {
            local
                .syntax()
                .ancestors()
                .find_map(ast::StmtList::cast)
                .is_some_and(|scope| scope.syntax() == list.syntax())
        })
        .filter(|local| {
            matches!(local.pat(), Some(ast::Pat::IdentPat(binding))
                if binding.name().is_some_and(|binding_name| binding_name.text() == name))
        })
        .max_by_key(|local| local.syntax().text_range().start())
}

fn final_type_reference_mutability(ty: &ast::Type) -> Option<bool> {
    let reference = ast::RefType::cast(ty.syntax().clone())?;
    if let Some(inner) = reference.ty()
        && let Some(mutable) = final_type_reference_mutability(&inner)
    {
        return Some(mutable);
    }
    Some(reference.mut_token().is_some())
}

fn final_reference_mutability(expression: &ast::Expr) -> Option<bool> {
    if let ast::Expr::ParenExpr(paren) = expression {
        return final_reference_mutability(&paren.expr()?);
    }
    if let ast::Expr::RefExpr(reference) = expression {
        if let Some(inner) = reference.expr()
            && let Some(mutable) = final_reference_mutability(&inner)
        {
            return Some(mutable);
        }
        return Some(reference.mut_token().is_some());
    }
    None
}

#[cfg(test)]
#[path = "tests/mut_mutex_lock.rs"]
mod tests;
