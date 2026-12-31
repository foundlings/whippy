use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};

#[derive(Clone, Copy)]
pub struct Site {
    ask: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        let trait_impl = node
            .parent()?
            .parent()
            .and_then(ast::Impl::cast)
            .is_some_and(|owner| owner.trait_().is_some());
        if function.unsafe_token().is_some()
            || !(trait_impl
                || function
                    .visibility()
                    .is_some_and(|v| v.visibility_inner().is_none()))
        {
            return None;
        }
        let body = function.body()?;
        if !body.syntax().descendants().any(|node| {
            if let Some(call) = ast::MacroCall::cast(node.clone()) {
                return call
                    .path()
                    .and_then(|p| p.segment())
                    .and_then(|s| s.name_ref())
                    .is_some_and(|name| name.text() == "println");
            }
            trait_impl && ast::CallExpr::can_cast(node.kind())
        }) {
            return None;
        }
        let root = node.ancestors().last()?;
        if !function.param_list()?.params().any(|parameter| {
            matches!(parameter.pat(), Some(ast::Pat::IdentPat(_)))
                && parameter
                    .ty()
                    .is_some_and(|ty| super::not_unsafe_ptr_arg_deref::raw_pointer_type(&ty, &root))
        }) {
            return None;
        }
        let name = function.name()?;
        Some(Self {
            ask: Ask {
                span: span(name.syntax().text_range()),
                want: Want::PrintedRawPointerOperations,
            },
        })
    }

    #[must_use]
    pub fn range(&self) -> TextRange {
        TextRange::new(self.ask.span.start.into(), self.ask.span.end.into())
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        self.ask
    }

    #[must_use]
    pub fn candidates(&self, facts: &Facts) -> Vec<Candidate> {
        let Some(Answer::Spans(spans)) = facts.answer(self.ask.span, self.ask.want) else {
            return Vec::new();
        };
        spans
            .iter()
            .map(|span| Candidate {
                lint: &super::not_unsafe_ptr_arg_deref::LINT,
                range: TextRange::new(span.start.into(), span.end.into()),
                message: "this public function might dereference a raw pointer but is not marked `unsafe`",
            })
            .collect()
    }
}

fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}
