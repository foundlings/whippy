use ra_ap_syntax::ast::HasArgList;
// Indexing suggestions for slice and vector lookups immediately unwrapped.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{collection_use::CollectionUse, Answer, Ask, Facts, Origin, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::get_unwrap",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    call: TextRange,
    receiver: TextRange,
    receiver_text: String,
    index_text: String,
    mutable: bool,
    needs_reference: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let unwrap = ast::MethodCallExpr::cast(node.clone())?;
        if unwrap.name_ref()?.text() != "unwrap" || unwrap.arg_list()?.args().next().is_some() {
            return None;
        }
        let ast::Expr::MethodCallExpr(get) = unwrap.receiver()? else {
            return None;
        };
        let method_name = get.name_ref()?;
        if !matches!(method_name.text(), "get" | "get_mut") {
            return None;
        }
        let index = get.arg_list()?.args().next()?;
        if get.arg_list()?.args().nth(1).is_some() {
            return None;
        }
        let receiver = get.receiver()?;
        if !matches!(receiver, ast::Expr::PathExpr(_)) {
            return None;
        }
        let parent = node.parent();
        let dereferenced = parent.as_ref().is_some_and(|parent| {
            ast::PrefixExpr::cast(parent.clone())
                .is_some_and(|prefix| prefix.op_token().is_some_and(|op| op.text() == "*"))
        });
        let range = if dereferenced {
            parent.as_ref()?.text_range()
        } else {
            node.text_range()
        };
        let needs_reference = !dereferenced
            && !parent.as_ref().is_some_and(|parent| {
                matches!(
                    parent.kind(),
                    ra_ap_syntax::SyntaxKind::METHOD_CALL_EXPR
                        | ra_ap_syntax::SyntaxKind::FIELD_EXPR
                        | ra_ap_syntax::SyntaxKind::INDEX_EXPR
                )
            });
        Some(Self {
            range,
            call: get.syntax().text_range(),
            receiver: receiver.syntax().text_range(),
            receiver_text: receiver.syntax().text().to_string(),
            index_text: index.syntax().text().to_string(),
            mutable: method_name.text() == "get_mut",
            needs_reference,
        })
    }

    #[must_use]
    pub fn questions(&self) -> [Ask; 2] {
        [
            crate::ask(self.call, Want::CollectionUse(CollectionUse::SliceFirst)),
            crate::ask(self.receiver, Want::Type),
        ]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        let [collection, receiver_type] = self.questions();
        if !matches!(
            facts.answer(collection.span, collection.want),
            Some(Answer::Holds(true))
        ) {
            return None;
        }
        let Answer::Type(original) = facts.answer(receiver_type.span, receiver_type.want)? else {
            return None;
        };
        let mut ty = original;
        while let Type::Reference(inner) = ty {
            ty = inner;
        }
        let is_vec = match ty {
            Type::Adt {
                origin: Origin::Builtin,
                path,
                ..
            } if path == "vec::Vec" => true,
            Type::Other => false,
            _ => return None,
        };
        let borrowed = if self.needs_reference {
            if self.mutable { "&mut " } else { "&" }
        } else {
            ""
        };
        let replacement = format!("{borrowed}{}[{}]", self.receiver_text, self.index_text);
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: if is_vec && self.mutable {
                    "called `.get_mut().unwrap()` on a Vec"
                } else if is_vec {
                    "called `.get().unwrap()` on a Vec"
                } else if self.mutable {
                    "called `.get_mut().unwrap()` on a slice"
                } else {
                    "called `.get().unwrap()` on a slice"
                },
            },
            crate::SourceEdit {
                range: self.range,
                replacement,
            },
        ))
    }
}

#[cfg(test)]
#[path = "tests/get_unwrap.rs"]
mod tests;
