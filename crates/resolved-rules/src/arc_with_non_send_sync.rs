use ra_ap_syntax::ast::HasArgList as _;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, Origin, Owner, Type, Want};
use whippy_levels::{Level, Lint};
use crate::synchronization_types::{ARC_NON_SEND_SYNC_TYPES, span};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::arc_with_non_send_sync",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    argument: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::CallExpr::cast(node.clone())?;
        let argument = call.arg_list()?.args().next()?;
        let callee = call.expr()?;
        let written = ast::PathExpr::cast(callee.syntax().clone())?;
        let path = written.path()?.syntax().text().to_string();
        (path.ends_with("Arc::new") || path == "Arc::new").then_some(Self {
            range: call.syntax().text_range(),
            argument: argument.syntax().text_range(),
        })
    }

    #[must_use]
    pub fn asks(&self) -> [Ask; 2] {
        [
            Ask {
                span: span(self.range),
                want: Want::Definition,
            },
            Ask {
                span: span(self.argument),
                want: Want::Type,
            },
        ]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let Definition::Method {
            owner:
                Owner::Inherent {
                    origin: Origin::Builtin,
                    path,
                },
            name,
        } = facts.definition(span(self.range))?
        else {
            return None;
        };
        if path != "sync::Arc" || name != "new" {
            return None;
        }
        let argument = facts.type_of(span(self.argument))?;
        let Type::Adt {
            origin: Origin::Builtin,
            path,
            arguments,
        } = argument
        else {
            return None;
        };
        let known_not_send_sync =
            ARC_NON_SEND_SYNC_TYPES.contains(&path.as_str()) && arguments.iter().all(concrete);
        known_not_send_sync.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "using `Arc` with a type that does not implement `Send` and `Sync`",
        })
    }
}

fn concrete(ty: &Type) -> bool {
    match ty {
        Type::Adt { arguments, .. } => arguments.iter().all(concrete),
        Type::Reference(inner) => concrete(inner),
        Type::Unknown => false,
        Type::Integer(_) | Type::Float(_) | Type::Never | Type::EmptyEnum => true,
        Type::Other => false,
    }
}

#[cfg(test)]
#[path = "tests/arc_with_non_send_sync.rs"]
mod tests;
