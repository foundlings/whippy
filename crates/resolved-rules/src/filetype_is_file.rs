use ra_ap_syntax::ast::HasArgList;
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Origin, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::filetype_is_file",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    receiver: TextRange,
    negated: bool,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        if call.name_ref()?.text() != "is_file" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        let call_range = call.syntax().text_range();
        let parent = call.syntax().parent();
        let negated = parent
            .as_ref()
            .and_then(|node| ast::PrefixExpr::cast(node.clone()))
            .is_some_and(|prefix| {
                prefix.op_kind() == Some(ast::UnaryOp::Not)
                    && prefix
                        .expr()
                        .is_some_and(|expr| expr.syntax() == call.syntax())
            });
        let range = if negated {
            parent?.text_range()
        } else {
            call_range
        };
        Some(Self {
            range,
            receiver: call.receiver()?.syntax().text_range(),
            negated,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.receiver, Want::Type)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.type_of(self.question().span),
            Some(Type::Adt { origin: Origin::Builtin, path, .. }) if path == "fs::FileType"
        )
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: if self.negated {
                "`!FileType::is_file()` only denies regular files"
            } else {
                "`FileType::is_file()` only covers regular files"
            },
        })
    }
}
