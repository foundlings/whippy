//! Shared written-shape recognition for iterator filters over standard Option and Result items.
use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::Lint;

pub static LINT_SOME: Lint<'static> = Lint {
    name: "clippy::iter_filter_is_some",
    groups: &["clippy::all", "clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

pub static LINT_OK: Lint<'static> = Lint {
    name: "clippy::iter_filter_is_ok",
    groups: &["clippy::all", "clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone, Copy)]
enum Predicate {
    Some,
    Ok,
}

impl Predicate {
    fn container(self) -> &'static str {
        match self {
            Self::Some => "Option",
            Self::Ok => "Result",
        }
    }

    fn lint(self) -> &'static Lint<'static> {
        match self {
            Self::Some => &LINT_SOME,
            Self::Ok => &LINT_OK,
        }
    }

    fn want(self) -> Want {
        match self {
            Self::Some => Want::IteratorFilterSome,
            Self::Ok => Want::IteratorFilterOk,
        }
    }

    fn message(self) -> &'static str {
        match self {
            Self::Some => "`filter` for `is_some` on iterator over `Option`",
            Self::Ok => "`filter` for `is_ok` on iterator over `Result`s",
        }
    }
}

/// A written filter predicate whose standard-item identity still needs semantic evidence.
pub struct Site {
    pub range: TextRange,
    expression: TextRange,
    predicate: Predicate,
}

impl Site {
    /// Recognize the written shape; semantic resolution is requested separately.
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "filter" || parent_is_map(&call) {
            return None;
        }
        let argument = one_argument(&call)?;
        if call.syntax().descendants_with_tokens().any(|element| {
            element
                .as_token()
                .is_some_and(|token| token.kind() == SyntaxKind::COMMENT)
        }) {
            return None;
        }
        let predicate = predicate(&argument)?;
        Some(Self {
            range: TextRange::new(
                argument.syntax().text_range().start(),
                call.syntax().text_range().end(),
            ),
            expression: call.syntax().text_range(),
            predicate,
        })
    }

    #[must_use]
    pub fn lint(&self) -> &'static Lint<'static> {
        self.predicate.lint()
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.expression, self.predicate.want())
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let question = self.question();
        if !matches!(
            facts.answer(question.span, question.want),
            Some(Answer::Holds(true))
        ) {
            return None;
        }
        Some(Candidate {
            range: self.range,
            lint: self.predicate.lint(),
            message: self.predicate.message(),
        })
    }
}

fn one_argument(call: &ast::MethodCallExpr) -> Option<ast::Expr> {
    let mut arguments = call.arg_list()?.args();
    let argument = arguments.next()?;
    arguments.next().is_none().then_some(argument)
}

fn parent_is_map(call: &ast::MethodCallExpr) -> bool {
    call.syntax()
        .parent()
        .and_then(ast::MethodCallExpr::cast)
        .is_some_and(|parent| {
            parent.name_ref().is_some_and(|name| name.text() == "map")
                && parent.receiver().is_some_and(|receiver| {
                    receiver.syntax().text_range() == call.syntax().text_range()
                })
        })
}

fn predicate(expression: &ast::Expr) -> Option<Predicate> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only direct paths and single-parameter closures can be filter predicates"
    )]
    match expression {
        ast::Expr::PathExpr(path) => path_predicate(path),
        ast::Expr::ClosureExpr(closure) => {
            let mut parameters = closure.param_list()?.params();
            let parameter = parameters.next()?;
            if parameters.next().is_some() {
                return None;
            }
            let binding = pattern_binding(parameter.pat()?)?;
            let body = crate::iterator_map_site::tail(closure.body()?)?;
            #[expect(
                clippy::wildcard_enum_match_arm,
                reason = "only direct predicate methods and associated predicate calls are relevant"
            )]
            match body {
                ast::Expr::MethodCallExpr(method) => {
                    if method.arg_list()?.args().next().is_some()
                        || !receiver_binding(method.receiver()?, &binding)
                    {
                        return None;
                    }
                    method_predicate(method.name_ref()?.text())
                },
                ast::Expr::CallExpr(call) => {
                    let mut arguments = call.arg_list()?.args();
                    let argument = arguments.next()?;
                    if arguments.next().is_some() || !path_binding(&argument, &binding) {
                        return None;
                    }
                    let ast::Expr::PathExpr(path) = call.expr()? else {
                        return None;
                    };
                    path_predicate(&path)
                },
                _ => None,
            }
        },
        _ => None,
    }
}

fn method_predicate(name: &str) -> Option<Predicate> {
    match name {
        "is_some" => Some(Predicate::Some),
        "is_ok" => Some(Predicate::Ok),
        _ => None,
    }
}

fn path_predicate(path: &ast::PathExpr) -> Option<Predicate> {
    let path = path.path()?;
    let method = path.segment()?.name_ref()?;
    let container = path.qualifier()?.segment()?.name_ref()?;
    let predicate = method_predicate(method.text())?;
    (container.text() == predicate.container()).then_some(predicate)
}

fn pattern_binding(pattern: ast::Pat) -> Option<String> {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only simple bindings and reference bindings can identify the closure input"
    )]
    match pattern {
        ast::Pat::IdentPat(binding) if binding.pat().is_none() => {
            Some(binding.name()?.text().to_owned())
        },
        ast::Pat::RefPat(reference) => pattern_binding(reference.pat()?),
        _ => None,
    }
}

fn receiver_binding(expression: ast::Expr, binding: &str) -> bool {
    single_path_name(&expression).is_some_and(|name| name.text() == binding)
}

fn path_binding(expression: &ast::Expr, binding: &str) -> bool {
    single_path_name(expression).is_some_and(|name| name.text() == binding)
}

fn single_path_name(expression: &ast::Expr) -> Option<ast::NameRef> {
    let ast::Expr::PathExpr(path) = expression else {
        return None;
    };
    let path = path.path()?;
    let mut segments = path.segments();
    let segment = segments.next()?;
    if segments.next().is_none() {
        segment.name_ref()
    } else {
        None
    }
}

#[cfg(test)]
#[path = "tests/iter_filter.rs"]
mod tests;
