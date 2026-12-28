//! Direct future and wake checks gathered during the existing syntax walk.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasName};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, FutureCheck, Span, Want};
use whippy_levels::{Level, Lint};

static MANUAL_ASYNC_FN: Lint<'static> = Lint {
    name: "clippy::manual_async_fn",
    groups: &["clippy::all", "clippy::default", "clippy::style"],
    default: Level::Warn,
};
static ASYNC_YIELDS_ASYNC: Lint<'static> = Lint {
    name: "clippy::async_yields_async",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: Level::Deny,
};
static REDUNDANT_ASYNC_BLOCK: Lint<'static> = Lint {
    name: "clippy::redundant_async_block",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};
static LET_UNDERSCORE_FUTURE: Lint<'static> = Lint {
    name: "clippy::let_underscore_future",
    groups: &["clippy::all", "clippy::default", "clippy::suspicious"],
    default: Level::Warn,
};
static MANUAL_NOOP_WAKER: Lint<'static> = Lint {
    name: "clippy::manual_noop_waker",
    groups: &["clippy::all", "clippy::default", "clippy::complexity"],
    default: Level::Warn,
};
static WAKER_CLONE_WAKE: Lint<'static> = Lint {
    name: "clippy::waker_clone_wake",
    groups: &["clippy::all", "clippy::default", "clippy::perf"],
    default: Level::Warn,
};

#[derive(Clone, Copy)]
enum Proof {
    Future,
    FunctionReturn,
    Wake,
    Waker,
}

struct Site {
    queried: TextRange,
    range: TextRange,
    lint: &'static Lint<'static>,
    proof: Proof,
    message: &'static str,
}

impl Site {
    fn ask(&self) -> Ask {
        let span = Span {
            start: self.queried.start().into(),
            end: self.queried.end().into(),
        };
        let want = match self.proof {
            Proof::Future => Want::FutureCheck(FutureCheck::Expression),
            Proof::FunctionReturn => Want::FutureCheck(FutureCheck::FunctionReturn),
            Proof::Wake => Want::FutureCheck(FutureCheck::WakeImplementation),
            Proof::Waker => Want::Type,
        };
        Ask { span, want }
    }

    fn candidate(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.ask();
        let proven = match self.proof {
            Proof::Waker => {
                matches!(
                    facts.type_of(question.span),
                    Some(whippy_evidence::Type::Adt {
                        origin: whippy_evidence::Origin::Builtin,
                        path,
                        ..
                    }) if path == "task::Waker"
                ) && facts.holds(question.span, Want::FutureCheck(FutureCheck::WakerClone))
            },
            Proof::Future | Proof::FunctionReturn | Proof::Wake => {
                facts.holds(question.span, question.want)
            },
        };
        proven.then_some(Candidate {
            lint: self.lint,
            range: self.range,
            message: self.message,
        })
    }

    fn asks(&self) -> impl Iterator<Item = Ask> {
        let question = self.ask();
        std::iter::once(question).chain(
            matches!(self.proof, Proof::Waker)
                .then_some(Ask {
                    span: question.span,
                    want: Want::FutureCheck(FutureCheck::WakerClone),
                }),
        )
    }
}

#[derive(Default)]
pub(crate) struct Sites(Vec<Site>);

impl Sites {
    pub(crate) fn observe(&mut self, node: &SyntaxNode) {
        if let Some(function) = ast::Fn::cast(node.clone()) {
            self.manual_async(&function);
        }
        if let Some(block) = ast::BlockExpr::cast(node.clone()) {
            self.async_block(&block);
        }
        if let Some(statement) = ast::LetStmt::cast(node.clone()) {
            self.discarded_future(&statement);
        }
        if let Some(implementation) = ast::Impl::cast(node.clone()) {
            self.noop_waker(&implementation);
        }
        if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            self.cloned_waker(&call);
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
            .flat_map(Site::asks)
    }

    pub(crate) fn candidates(&self, facts: &Facts) -> impl Iterator<Item = Candidate> + '_ {
        self.0.iter().filter_map(|site| site.candidate(facts))
    }

    fn manual_async(&mut self, function: &ast::Fn) {
        if function.async_token().is_some()
            || function.param_list().is_some_and(|parameters| {
                parameters.syntax().text().to_string().contains('&')
            })
            || !function
                .ret_type()
                .is_some_and(|ty| ty.syntax().text().to_string().contains("Future"))
        {
            return;
        }
        if function
            .body()
            .is_none_or(|body| body.statements().next().is_some())
        {
            return;
        }
        let Some(return_type) = function.ret_type() else { return };
        let Some(ast::Expr::BlockExpr(future)) = function.body().and_then(|body| body.tail_expr()) else {
            return;
        };
        if future.async_token().is_none() {
            return;
        }
        self.0.push(Site {
            queried: return_type.syntax().text_range(),
            range: function.syntax().text_range(),
            lint: &MANUAL_ASYNC_FN,
            proof: Proof::FunctionReturn,
            message: "this function can be simplified using the `async fn` syntax",
        });
    }

    fn async_block(&mut self, block: &ast::BlockExpr) {
        if block.async_token().is_none() {
            return;
        }
        let Some(expression) = block.tail_expr() else { return };
        if let ast::Expr::AwaitExpr(awaited) = &expression {
            if block.statements().next().is_none()
                && block.syntax().text().to_string().starts_with("async move")
                && let Some(future) = awaited.expr()
            {
                #[expect(
                    clippy::wildcard_enum_match_arm,
                    reason = "only a path or a nested async block has side-effect-free evaluation"
                )]
                let simple_receiver = match &future {
                    ast::Expr::PathExpr(_) => true,
                    ast::Expr::BlockExpr(inner) => inner.async_token().is_some(),
                    _ => false,
                };
                if simple_receiver {
                    self.0.push(Site {
                        queried: future.syntax().text_range(),
                        range: block.syntax().text_range(),
                        lint: &REDUNDANT_ASYNC_BLOCK,
                        proof: Proof::Future,
                        message: "this async expression only awaits a single future",
                    });
                }
            }
            return;
        }
        if block.statements().next().is_none() {
            self.0.push(Site {
                queried: expression.syntax().text_range(),
                range: expression.syntax().text_range(),
                lint: &ASYNC_YIELDS_ASYNC,
                proof: Proof::Future,
                message: "an async construct yields a type which is itself awaitable",
            });
        }
    }

    fn discarded_future(&mut self, statement: &ast::LetStmt) {
        if statement.ty().is_some() || !matches!(statement.pat(), Some(ast::Pat::WildPat(_))) {
            return;
        }
        let Some(initializer) = statement.initializer() else { return };
        self.0.push(Site {
            queried: initializer.syntax().text_range(),
            range: statement.syntax().text_range(),
            lint: &LET_UNDERSCORE_FUTURE,
            proof: Proof::Future,
            message: "non-binding `let` on a future",
        });
    }

    fn noop_waker(&mut self, implementation: &ast::Impl) {
        let Some(trait_) = implementation.trait_() else { return };
        let Some(items) = implementation.assoc_item_list() else { return };
        let methods = items
            .assoc_items()
            .filter_map(|item| match item {
                ast::AssocItem::Fn(function) => Some(function),
                ast::AssocItem::Const(_) | ast::AssocItem::MacroCall(_) | ast::AssocItem::TypeAlias(_) => None,
            })
            .collect::<Vec<_>>();
        if methods.len() < 2
            || methods.iter().any(|function| {
                function
                    .body()
                    .is_none_or(|body| body.statements().next().is_some() || body.tail_expr().is_some())
            })
        {
            return;
        }
        self.0.push(Site {
            queried: implementation.syntax().text_range(),
            range: trait_.syntax().text_range(),
            lint: &MANUAL_NOOP_WAKER,
            proof: Proof::Wake,
            message: "manual implementation of a no-op waker",
        });
    }

    fn cloned_waker(&mut self, call: &ast::MethodCallExpr) {
        if !call.name_ref().is_some_and(|name| name.text() == "wake") {
            return;
        }
        let Some(ast::Expr::MethodCallExpr(clone)) = call.receiver() else { return };
        if !clone.name_ref().is_some_and(|name| name.text() == "clone") {
            return;
        }
        self.0.push(Site {
            queried: clone.syntax().text_range(),
            range: call.syntax().text_range(),
            lint: &WAKER_CLONE_WAKE,
            proof: Proof::Waker,
            message: "cloning a `Waker` only to wake it",
        });
    }
}
