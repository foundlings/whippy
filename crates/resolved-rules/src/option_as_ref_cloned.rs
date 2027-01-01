use ra_ap_syntax::ast::HasArgList;
use crate::ask;
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::option_as_ref_cloned",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    receiver: TextRange,
    view: View,
}

enum View {
    Shared,
    Mutable,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        if call.name_ref()?.text() != "cloned" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        let ast::Expr::MethodCallExpr(view) = call.receiver()? else {
            return None;
        };
        let method = view.name_ref()?;
        let view_name = match method.text() {
            "as_ref" => View::Shared,
            "as_mut" => View::Mutable,
            _ => return None,
        };
        if view.arg_list()?.args().next().is_some() {
            return None;
        }
        let receiver = view.receiver()?.syntax().text_range();
        Some(Self {
            range: TextRange::new(
                method.syntax().text_range().start(),
                call.name_ref()?.syntax().text_range().end(),
            ),
            receiver,
            view: view_name,
        })
    }

    #[must_use]
    pub fn question(&self) -> whippy_evidence::Ask {
        ask(self.receiver, Want::Type)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let mut ty = facts.type_of(self.question().span)?;
        while let Type::Reference(inner) = ty {
            ty = inner;
        }
        matches!(
            ty,
            Type::Adt {
                origin: whippy_evidence::Origin::Builtin,
                path,
                ..
            } if path == "option::Option"
        )
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: match self.view {
                View::Shared => "cloning an `Option<_>` using `.as_ref().cloned()`",
                View::Mutable => "cloning an `Option<_>` using `.as_mut().cloned()`",
            },
        })
    }
}
