//! Iterator consumers that may fail to reach an end.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::maybe_infinite_iter",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    question: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        let name_ref = call.name_ref()?;
        let name = name_ref.text();
        let search = matches!(
            name,
            "find" | "rfind" | "position" | "rposition" | "any" | "all"
        );
        if !search
            && !matches!(
                name,
                "count"
                    | "fold"
                    | "for_each"
                    | "partition"
                    | "max"
                    | "max_by"
                    | "max_by_key"
                    | "min"
                    | "min_by"
                    | "min_by_key"
                    | "sum"
                    | "product"
            )
        {
            return None;
        }
        let receiver = crate::iterator_map_site::bare(call.receiver()?)?;
        if matches!(&receiver, ast::Expr::MethodCallExpr(method) if method.name_ref().is_some_and(|n|n.text()=="take"))
        {
            return None;
        }
        if !search
            && !receiver
                .syntax()
                .descendants()
                .filter_map(ast::MethodCallExpr::cast)
                .any(|method| {
                    method
                        .name_ref()
                        .is_some_and(|n| matches!(n.text(), "scan" | "take_while"))
                })
        {
            return None;
        }
        Some(Self {
            range: call.syntax().text_range(),
            question: crate::ask(call.syntax().text_range(), Want::PossibleInfiniteConsumer),
        })
    }

    #[must_use]
    pub const fn ask(&self) -> Ask {
        self.question
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(
            facts.answer(self.question.span, self.question.want),
            Some(Answer::Holds(true))
        )
        .then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "possible infinite iteration detected",
        })
    }
}

#[cfg(test)]
#[path = "tests/maybe_infinite_iter.rs"]
mod tests;
