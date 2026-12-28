use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, Origin, Owner, StandardItem, Type, Want};
use whippy_levels::Lint;

use crate::{ask, code_range, extraction::ungroup};

#[derive(Clone, Copy)]
pub(crate) enum Container {
    Option,
    Result,
    OptionOrResult,
}

impl Container {
    fn includes(self, path: &str) -> bool {
        matches!(
            (self, path),
            (Self::Option | Self::OptionOrResult, "option::Option")
                | (Self::Result | Self::OptionOrResult, "result::Result")
        )
    }
}

pub(crate) enum Proof {
    Holds(Ask),
    Method(Ask, Container),
    NamedMethod(Ask, Container, &'static str),
    Unadjusted(Ask, Container),
}

impl Proof {
    pub(crate) fn item(node: &impl AstNode, item: StandardItem) -> Self {
        Self::Holds(ask(node.syntax().text_range(), Want::StandardItem(item)))
    }

    pub(crate) fn unchanged(node: &impl AstNode) -> Self {
        Self::Holds(ask(node.syntax().text_range(), Want::UnadjustedExpression))
    }

    pub(crate) fn method(node: &impl AstNode, owner: Container) -> Self {
        Self::Method(ask(node.syntax().text_range(), Want::Definition), owner)
    }

    pub(crate) fn named_method(node: &impl AstNode, owner: Container, name: &'static str) -> Self {
        Self::NamedMethod(
            ask(node.syntax().text_range(), Want::Definition),
            owner,
            name,
        )
    }

    pub(crate) fn unadjusted(node: &impl AstNode, container: Container) -> Self {
        Self::Unadjusted(ask(node.syntax().text_range(), Want::Type), container)
    }

    fn ask(&self) -> Ask {
        match self {
            Self::Holds(ask)
            | Self::Method(ask, _)
            | Self::NamedMethod(ask, _, _)
            | Self::Unadjusted(ask, _) => *ask,
        }
    }

    fn holds(&self, facts: &Facts) -> bool {
        match *self {
            Self::Holds(ask) => facts.holds(ask.span, ask.want),
            Self::Method(ask, container) => matches!(
                facts.definition(ask.span),
                Some(Definition::Method { owner: Owner::Inherent { origin: Origin::Builtin, path }, .. })
                    if container.includes(path)
            ),
            Self::NamedMethod(ask, container, name) => matches!(
                facts.definition(ask.span),
                Some(Definition::Method { owner: Owner::Inherent { origin: Origin::Builtin, path }, name: found })
                    if container.includes(path) && found == name
            ),
            Self::Unadjusted(ask, container) => matches!(
                facts.type_of(ask.span),
                Some(Type::Adt { origin: Origin::Builtin, path, .. }) if container.includes(path)
            ),
        }
    }
}

pub struct Site {
    pub range: TextRange,
    pub lint: &'static Lint<'static>,
    message: &'static str,
    required: Vec<Proof>,
    alternatives: Vec<Proof>,
}

impl Site {
    pub(crate) fn new(
        node: &SyntaxNode,
        lint: &'static Lint<'static>,
        message: &'static str,
        required: impl IntoIterator<Item = Proof>,
    ) -> Self {
        Self {
            range: code_range(node),
            lint,
            message,
            required: required.into_iter().collect(),
            alternatives: Vec::new(),
        }
    }

    pub(crate) fn starting_at(mut self, start: &ast::NameRef) -> Self {
        self.range = TextRange::new(start.syntax().text_range().start(), self.range.end());
        self
    }

    pub(crate) fn with_alternatives(mut self, alternatives: Vec<Proof>) -> Self {
        self.alternatives = alternatives;
        self
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> + '_ {
        self.required
            .iter()
            .chain(&self.alternatives)
            .map(Proof::ask)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (self.required.iter().all(|proof| proof.holds(facts))
            && (self.alternatives.is_empty()
                || self.alternatives.iter().any(|proof| proof.holds(facts))))
        .then_some(Candidate {
            lint: self.lint,
            range: self.range,
            message: self.message,
        })
    }
}

pub(crate) fn one(call: &impl HasArgList) -> Option<ast::Expr> {
    let args = call.arg_list()?;
    let mut args = args.args();
    let only = ungroup(args.next()?)?;
    args.next().is_none().then_some(only)
}

pub(crate) fn pair(call: &impl HasArgList) -> Option<(ast::Expr, ast::Expr)> {
    let args = call.arg_list()?;
    let mut args = args.args();
    let first = ungroup(args.next()?)?;
    let second = ungroup(args.next()?)?;
    args.next().is_none().then_some((first, second))
}

pub(crate) fn path(expr: ast::Expr) -> Option<ast::PathExpr> {
    let ast::Expr::PathExpr(path) = ungroup(expr)? else {
        return None;
    };
    Some(path)
}

pub(crate) fn constructor(expr: ast::Expr) -> Option<ast::PathExpr> {
    let ast::Expr::CallExpr(call) = ungroup(expr)? else {
        return None;
    };
    one(&call)?;
    path(call.expr()?)
}

pub(crate) fn closure(expr: ast::Expr) -> Option<(ast::Pat, ast::Expr)> {
    let ast::Expr::ClosureExpr(closure) = ungroup(expr)? else {
        return None;
    };
    let params = closure.param_list()?;
    let mut params = params.params();
    let parameter = params.next()?.pat()?;
    if params.next().is_some() {
        return None;
    }
    Some((parameter, closure.body()?))
}

pub(crate) fn empty_blocks(mut body: ast::Expr) -> Option<ast::Expr> {
    loop {
        body = ungroup(body)?;
        let ast::Expr::BlockExpr(block) = body else {
            return Some(body);
        };
        if block.modifier().is_some() || block.label().is_some() {
            return None;
        }
        let statements = block.stmt_list()?;
        if statements.statements().next().is_some() {
            return None;
        }
        body = statements.tail_expr()?;
    }
}

pub(crate) fn forwards(parameter: ast::Pat, expression: ast::Expr) -> Option<()> {
    use ast::HasName;
    let ast::Pat::IdentPat(parameter) = parameter else {
        return None;
    };
    if parameter.ref_token().is_some() || parameter.pat().is_some() {
        return None;
    }
    let written = path(expression)?.path()?;
    (written.as_single_name_ref()?.text() == parameter.name()?.text()).then_some(())
}

#[cfg(test)]
pub(crate) fn control(
    lower: impl Fn(&SyntaxNode) -> Vec<Site>,
    positive: &str,
    negative: &str,
    primary: &str,
    question: Want,
) {
    use ra_ap_syntax::{Edition, SourceFile};

    let sites = |written: &str| {
        SourceFile::parse(written, Edition::Edition2024)
            .tree()
            .syntax()
            .descendants()
            .flat_map(|node| lower(&node))
            .collect::<Vec<_>>()
    };
    let retained = sites(positive);
    assert!(!retained.is_empty());
    assert!(retained.iter().all(|site| {
        Some(usize::from(site.range.start())) == positive.find(primary)
            && site.check(&Facts::default()).is_none()
    }));
    assert!(
        retained
            .iter()
            .flat_map(Site::questions)
            .any(|ask| ask.want == question)
    );
    assert!(sites(negative).is_empty());
}
