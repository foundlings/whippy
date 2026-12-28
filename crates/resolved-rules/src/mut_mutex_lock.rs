use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};
use crate::synchronization_types::{span, type_of};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::mut_mutex_lock",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    receiver: TextRange,
    mutably_borrowed: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "lock" {
            return None;
        }
        let receiver = call.receiver()?;
        let mutably_borrowed = mutable_receiver(node, &receiver);
        Some(Self {
            range: call.name_ref()?.syntax().text_range(),
            receiver: receiver.syntax().text_range(),
            mutably_borrowed,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        Ask { span: span(self.receiver), want: Want::Type }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ty = type_of(facts, self.receiver)?;
        (self.mutably_borrowed && mutex_type(ty)).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "calling `&mut Mutex::lock` unnecessarily locks an exclusive (mutable) reference",
        })
    }
}

fn mutex_type(ty: &Type) -> bool {
    match ty {
        Type::Adt { origin: whippy_evidence::Origin::Builtin, path, .. } => path == "sync::Mutex",
        Type::Reference(inner) => mutex_type(inner),
        Type::Integer(_) | Type::Float(_) | Type::Never | Type::EmptyEnum | Type::Other | Type::Unknown => false,
    }
}

fn mutable_receiver(node: &SyntaxNode, receiver: &ast::Expr) -> bool {
    if let Some(mutable) = final_reference_mutability(receiver) {
        return mutable;
    }
    let Some(path) = ast::PathExpr::cast(receiver.syntax().clone()) else {
        return false;
    };
    let Some(name) = path.path().and_then(|path| path.as_single_name_ref()) else {
        return false;
    };
    let name = name.text();
    let Some(function) = node.ancestors().find_map(ast::Fn::cast) else {
        return false;
    };
    let local_reference = function.syntax().descendants().filter_map(ast::LetStmt::cast).any(|local| {
        let Some(pattern) = local.pat() else { return false; };
        if pattern.syntax().text().to_string().split_whitespace().last() != Some(name) {
            return false;
        }
        local.initializer().and_then(|value| final_reference_mutability(&value)) == Some(true)
    });
    local_reference || function.syntax().descendants().filter_map(ast::Param::cast).any(|parameter| {
        parameter.pat().is_some_and(|pattern| pattern.syntax().text().to_string() == name)
            && parameter.ty().and_then(final_type_reference_mutability) == Some(true)
    })
}

fn final_type_reference_mutability(ty: ast::Type) -> Option<bool> {
    let reference = ast::RefType::cast(ty.syntax().clone())?;
    if let Some(inner) = reference.ty() {
        if let Some(mutable) = final_type_reference_mutability(inner) {
            return Some(mutable);
        }
    }
    Some(reference.mut_token().is_some())
}

fn final_reference_mutability(expression: &ast::Expr) -> Option<bool> {
    if let ast::Expr::ParenExpr(paren) = expression {
        return final_reference_mutability(&paren.expr()?);
    }
    if let ast::Expr::RefExpr(reference) = expression {
        if let Some(inner) = reference.expr() {
            if let Some(mutable) = final_reference_mutability(&inner) {
                return Some(mutable);
            }
        }
        return Some(reference.mut_token().is_some());
    }
    None
}

#[cfg(test)]
#[path = "tests/mut_mutex_lock.rs"]
mod tests;
