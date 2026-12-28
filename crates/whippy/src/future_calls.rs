//! Wire the future and wake rules into the file walk.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts};
use whippy_levels::Lint;
use whippy_resolved_rules::{
    future_site::Site, manual_async_fn, async_yields_async, redundant_async_block,
    let_underscore_future, manual_noop_waker, waker_clone_wake,
};

#[derive(Default)]
pub(crate) struct Sites(Vec<Site>);

impl Sites {
    pub(crate) fn observe(&mut self, node: &SyntaxNode) {
        if let Some(function) = ast::Fn::cast(node.clone()) {
            self.0.extend(manual_async_fn::lower(&function));
        } else if let Some(block) = ast::BlockExpr::cast(node.clone()) {
            self.0.extend(async_yields_async::lower(&block));
            self.0.extend(redundant_async_block::lower(&block));
        } else if let Some(statement) = ast::LetStmt::cast(node.clone()) {
            self.0.extend(let_underscore_future::lower(&statement));
        } else if let Some(implementation) = ast::Impl::cast(node.clone()) {
            self.0.extend(manual_noop_waker::lower(&implementation));
        } else if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            self.0.extend(waker_clone_wake::lower(&call));
        }
    }
    pub(crate) fn asks<'a>(
        &'a self,
        enabled: impl Fn(TextRange, &'static Lint<'static>) -> bool + 'a,
        every: bool,
    ) -> impl Iterator<Item = Ask> + 'a {
        self.0
            .iter()
            .filter(move |site| every || enabled(site.range, site.lint))
            .map(Site::question)
    }

    pub(crate) fn candidates<'a>(
        &'a self,
        facts: &'a Facts,
    ) -> impl Iterator<Item = Candidate> + 'a {
        self.0.iter().filter_map(move |site| site.check(facts))
    }
}
