use crate::{ask, code_range};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, IteratorCheck, Want};
use whippy_levels::Lint;

/// A written iterator diagnostic and the single proof required to emit it.
pub struct Site {
    asked: TextRange,
    pub range: TextRange,
    pub lint: &'static Lint<'static>,
    proof: IteratorCheck,
    message: &'static str,
    edit: Option<crate::SourceEdit>,
    borrowed_edit: Option<crate::SourceEdit>,
    edit_questions: Vec<Ask>,
    edit_proof: Option<Ask>,
    always_borrow: bool,
    receiver_edits: Vec<(whippy_evidence::ReceiverAdjustment, crate::SourceEdit)>,
}

impl Site {
    pub(crate) fn new(
        node: &SyntaxNode,
        range: TextRange,
        lint: &'static Lint<'static>,
        proof: IteratorCheck,
        message: &'static str,
    ) -> Self {
        Self {
            asked: node.text_range(),
            range,
            lint,
            proof,
            message,
            edit: None,
            borrowed_edit: None,
            edit_questions: Vec::new(),
            edit_proof: None,
            always_borrow: false,
            receiver_edits: Vec::new(),
        }
    }

    pub(crate) fn on_call(
        call: &ast::MethodCallExpr,
        lint: &'static Lint<'static>,
        proof: IteratorCheck,
        message: &'static str,
    ) -> Self {
        Self::new(
            call.syntax(),
            code_range(call.syntax()),
            lint,
            proof,
            message,
        )
    }

    pub(crate) fn with_edits(
        mut self,
        edit: crate::SourceEdit,
        borrowed_edit: crate::SourceEdit,
        questions: Vec<Ask>,
        always_borrow: bool,
    ) -> Self {
        self.edit_proof = Some(ask(
            self.asked,
            Want::IteratorCheck(IteratorCheck::WhileLetEdit),
        ));
        self.edit = Some(edit);
        self.borrowed_edit = Some(borrowed_edit);
        self.edit_questions = questions;
        self.always_borrow = always_borrow;
        self
    }

    pub(crate) fn with_receiver_edits(
        mut self,
        edits: Vec<(whippy_evidence::ReceiverAdjustment, crate::SourceEdit)>,
    ) -> Self {
        self.receiver_edits = edits;
        self
    }

    #[must_use]
    pub fn edit_range(&self) -> Option<TextRange> {
        self.edit.as_ref().map(|edit| edit.range)
    }

    #[must_use]
    pub fn source_edit(&self, facts: &Facts) -> Option<&crate::SourceEdit> {
        if !self.receiver_edits.is_empty() {
            let proof = self.question();
            let Some(whippy_evidence::Answer::ReceiverAdjustment(Some(adjustment))) =
                facts.answer(proof.span, proof.want)
            else {
                return None;
            };
            return self.receiver_edits.iter().find_map(|(candidate, edit)| {
                (*candidate == adjustment).then_some(edit)
            });
        }
        let proof = self.edit_proof?;
        if !facts.holds(proof.span, proof.want) {
            return None;
        }
        let mut borrowed = self.always_borrow;
        for question in &self.edit_questions {
            match facts.answer(question.span, question.want) {
                Some(whippy_evidence::Answer::Holds(true)) => borrowed = true,
                Some(whippy_evidence::Answer::Holds(false)) => {},
                _ => return None,
            }
        }
        if borrowed {
            self.borrowed_edit.as_ref()
        } else {
            self.edit.as_ref()
        }
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        std::iter::once(self.question())
            .chain(self.edit_proof)
            .chain(self.edit_questions.iter().copied())
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        ask(self.asked, Want::IteratorCheck(self.proof))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        let holds = if !self.receiver_edits.is_empty() {
            matches!(facts.answer(question.span, question.want), Some(whippy_evidence::Answer::ReceiverAdjustment(Some(_))))
        } else {
            facts.holds(question.span, question.want)
        };
        holds
            .then_some(Candidate {
                lint: self.lint,
                range: self.range,
                message: self.message,
            })
    }
}

#[must_use]
pub(crate) fn explicit_into_iter_loop(expression: &ast::ForExpr) -> Option<Site> {
    let ast::Expr::MethodCallExpr(call) = crate::extraction::ungroup(expression.iterable()?)? else {
        return None;
    };
    if !no_arguments(&call, "into_iter")
        || call.syntax().ancestors().any(|ancestor| ast::MacroCall::can_cast(ancestor.kind()))
    {
        return None;
    }
    let receiver = call.receiver()?;
    if matches!(crate::extraction::ungroup(receiver.clone()), Some(ast::Expr::MacroExpr(_))) {
        return None;
    }
    let range = call.syntax().text_range();
    let site = Site::new(
        call.syntax(),
        range,
        &crate::explicit_into_iter_loop::LINT,
        IteratorCheck::ExplicitIntoIterLoop,
        "it is more concise to loop over containers instead of using explicit iteration methods",
    );
    let receiver_text = receiver.syntax().text().to_string();
    let edits = [
        (whippy_evidence::ReceiverAdjustment::None, receiver_text.clone()),
        (whippy_evidence::ReceiverAdjustment::Borrow, format!("&{receiver_text}")),
        (whippy_evidence::ReceiverAdjustment::BorrowMut, format!("&mut {receiver_text}")),
        (whippy_evidence::ReceiverAdjustment::Reborrow, format!("&*{receiver_text}")),
        (whippy_evidence::ReceiverAdjustment::ReborrowMut, format!("&mut *{receiver_text}")),
    ]
    .into_iter()
    .map(|(adjustment, replacement)| {
        (adjustment, crate::SourceEdit { range, replacement })
    })
    .collect();
    Some(site.with_receiver_edits(edits))
}

pub(crate) fn argument(call: &ast::MethodCallExpr, method: &str) -> Option<ast::Expr> {
    if call.name_ref()?.text() != method {
        return None;
    }
    let mut arguments = call.arg_list()?.args();
    let argument = arguments.next()?;
    arguments.next().is_none().then_some(argument)
}

pub(crate) fn no_arguments(call: &ast::MethodCallExpr, method: &str) -> bool {
    call.name_ref().is_some_and(|name| name.text() == method)
        && call
            .arg_list()
            .is_some_and(|args| args.args().next().is_none())
}

pub(crate) fn inner(call: &ast::MethodCallExpr) -> Option<ast::MethodCallExpr> {
    let ast::Expr::MethodCallExpr(inner) = crate::extraction::ungroup(call.receiver()?)? else {
        return None;
    };
    Some(inner)
}

/// An explicit standard collection iterator used directly as a `for` iterable.
#[cfg(test)]
pub(crate) fn rejected_method(
    lower: impl Fn(&SyntaxNode) -> Option<Site>,
    snippet: &str,
    expression: &str,
) {
    use ra_ap_syntax::{Edition, SourceFile};
    use whippy_evidence::{Answer, Fact, Provenance};
    let tree = SourceFile::parse(snippet, Edition::Edition2024).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| lower(&node))
        .collect();
    assert_eq!(sites.len(), 1);
    for site in sites {
        assert_eq!(
            Some(usize::from(site.range.start())),
            snippet.rfind(expression)
        );
        let facts = std::iter::once(Fact {
            ask: site.question(),
            provenance: Provenance::Source,
            answer: Answer::Holds(false),
        })
        .collect();
        assert!(site.check(&facts).is_none());
        assert!(site.check(&Facts::default()).is_none());
    }
}

#[cfg(test)]
pub(crate) fn control(
    lower: impl Fn(&SyntaxNode) -> Option<Site>,
    snippet: &str,
    primary: Option<&str>,
) {
    use ra_ap_syntax::{Edition, SourceFile};
    use whippy_evidence::{Answer, Fact, Provenance};
    let tree = SourceFile::parse(snippet, Edition::Edition2024).tree();
    let sites: Vec<_> = tree
        .syntax()
        .descendants()
        .filter_map(|node| lower(&node))
        .collect();
    if let Some(primary) = primary {
        assert_eq!(sites.len(), 1);
        for site in sites {
            assert_eq!(
                Some(usize::from(site.range.start())),
                snippet.rfind(primary)
            );
            assert!(site.check(&Facts::default()).is_none());
            let facts = std::iter::once(Fact {
                ask: site.question(),
                provenance: Provenance::Source,
                answer: Answer::Holds(true),
            })
            .collect();
            assert!(site.check(&facts).is_some());
        }
    } else {
        assert!(sites.is_empty());
    }
}
