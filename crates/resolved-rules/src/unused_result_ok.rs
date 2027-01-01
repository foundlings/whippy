use ra_ap_syntax::ast::HasArgList;
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Origin, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unused_result_ok",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    receiver: TextRange,
    pub replacement: String,
}

impl Site {
    #[must_use]
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        if call.name_ref()?.text() != "ok" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        let statement = ast::ExprStmt::cast(call.syntax().parent()?)?;
        statement.semicolon_token()?;
        let receiver = call.receiver()?;
        if matches!(receiver, ast::Expr::MacroExpr(_)) {
            return None;
        }
        let receiver_range = receiver.syntax().text_range();
        Some(Self {
            range: call.syntax().text_range(),
            receiver: receiver_range,
            replacement: format!("let _ = {}", receiver.syntax().text()),
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.receiver, Want::Type)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        matches!(
            facts.type_of(question.span),
            Some(Type::Adt {
                origin: Origin::Builtin,
                path,
                ..
            }) if path == "result::Result"
        )
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "ignoring a result with `.ok()` is misleading",
        })
    }
}
