use ra_ap_syntax::ast::HasArgList as _;
use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, StandardItem, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::drop_non_drop",
    groups: &["clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    call: TextRange,
    argument: TextRange,
    exempt_match_arm: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let (name, calling) = crate::Calling::lower(node)?;
        if name != "drop" {
            return None;
        }
        let call = ast::CallExpr::cast(node.clone())?;
        let argument = call.arg_list()?.args().next()?;
        Some(Self {
            range: calling.range,
            call: calling.range,
            argument: argument.syntax().text_range(),
            exempt_match_arm: calling.drop_exempt_match_arm,
        })
    }

    #[must_use]
    pub fn asks(&self) -> [Ask; 5] {
        [
            ask(self.call, Want::StandardItem(StandardItem::MemoryDrop)),
            ask(self.call, Want::DropsCopy),
            ask(self.call, Want::DropsReference),
            ask(self.argument, Want::NeedsDrop),
            ask(self.argument, Want::MustUse),
        ]
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        if self.exempt_match_arm {
            return None;
        }
        let standard = ask(self.call, Want::StandardItem(StandardItem::MemoryDrop));
        let copy = ask(self.call, Want::DropsCopy);
        let reference = ask(self.call, Want::DropsReference);
        let needs_drop = ask(self.argument, Want::NeedsDrop);
        let must_use = ask(self.argument, Want::MustUse);
        if !facts.holds(standard.span, standard.want)
            || !matches!(
                facts.answer(copy.span, copy.want),
                Some(Answer::Holds(false))
            )
            || !matches!(
                facts.answer(reference.span, reference.want),
                Some(Answer::Holds(false))
            )
            || !matches!(
                facts.answer(must_use.span, must_use.want),
                Some(Answer::Holds(false))
            )
            || !matches!(
                facts.answer(needs_drop.span, needs_drop.want),
                Some(Answer::Holds(false))
            )
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "call to `std::mem::drop` with a value which does not implement `Drop`",
        })
    }
}

fn ask(range: TextRange, want: Want) -> Ask {
    Ask {
        span: Span {
            start: range.start().into(),
            end: range.end().into(),
        },
        want,
    }
}

#[cfg(test)]
#[path = "tests/drop_non_drop.rs"]
mod tests;
