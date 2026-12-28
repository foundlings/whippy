use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, ForwardingModel, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::redundant_closure",
    groups: &["clippy::style", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

#[derive(Clone, Copy)]
pub struct Forwarding {
    pub range: TextRange,
    closure: TextRange,
}

pub(crate) fn ungroup(mut expression: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(group) = expression {
        expression = group.expr()?;
    }
    Some(expression)
}

pub(crate) fn forwards(parameter: &ast::Param, argument: ast::Expr) -> Option<()> {
    if parameter
        .ty()
        .is_some_and(|ty| !matches!(ty, ast::Type::InferType(_)))
    {
        return None;
    }
    let ast::Pat::IdentPat(binding) = parameter.pat()? else {
        return None;
    };
    if binding.ref_token().is_some() || binding.mut_token().is_some() || binding.pat().is_some() {
        return None;
    }
    let ast::Expr::PathExpr(argument) = ungroup(argument)? else {
        return None;
    };
    let path = argument.path()?;
    if path.qualifier().is_some() {
        return None;
    }
    (path.segment()?.name_ref()?.text() == binding.name()?.text()).then_some(())
}

fn grouped(closure: &ast::ClosureExpr) -> Option<SyntaxNode> {
    if closure.ret_type().is_some()
        || closure.for_binder().is_some()
        || closure.async_token().is_some()
        || closure.gen_token().is_some()
        || closure.const_token().is_some()
        || closure.static_token().is_some()
    {
        return None;
    }
    let mut argument = closure.syntax().clone();
    while let Some(group) = argument
        .parent()
        .filter(|node| ast::ParenExpr::can_cast(node.kind()))
    {
        argument = group;
    }
    Some(argument)
}

pub(crate) fn argument_range(closure: &ast::ClosureExpr) -> Option<TextRange> {
    as_argument(&grouped(closure)?)
}

fn as_argument(argument: &SyntaxNode) -> Option<TextRange> {
    let arguments = ast::ArgList::cast(argument.parent()?)?;
    let outer = arguments.syntax().parent()?;
    if !ast::CallExpr::can_cast(outer.kind()) && !ast::MethodCallExpr::can_cast(outer.kind()) {
        return None;
    }
    Some(crate::code_range(argument))
}

impl Forwarding {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let closure = ast::ClosureExpr::cast(node.clone())?;
        let group = grouped(&closure)?;
        let range = if let Some(immediate) = group.parent().and_then(ast::CallExpr::cast) {
            if immediate.expr()?.syntax() != &group
                || immediate.arg_list()?.args().count() != closure.param_list()?.params().count()
            {
                return None;
            }
            crate::code_range(&group)
        } else {
            as_argument(&group)?
        };
        let body = ungroup(closure.body()?)?;
        if let ast::Expr::MacroExpr(invocation) = body {
            let call = invocation.macro_call()?;
            let path = call.path()?;
            let tree = call.token_tree()?;
            if as_argument(&group).is_none()
                || closure.param_list()?.params().next().is_some()
                || path.as_single_name_ref()?.text() != "vec"
                || tree.right_delimiter_token().is_none()
                || ast::TokenTreeChildren::new(&tree).next().is_some()
            {
                return None;
            }
            return Some(Self {
                range,
                closure: node.text_range(),
            });
        }
        let ast::Expr::CallExpr(call) = body else {
            return None;
        };
        if !matches!(ungroup(call.expr()?)?, ast::Expr::PathExpr(_))
            || call
                .syntax()
                .descendants()
                .any(|node| ast::MacroCall::can_cast(node.kind()))
        {
            return None;
        }
        let parameters = closure.param_list()?;
        let forwarded = call.arg_list()?;
        if parameters.params().count() != forwarded.args().count()
            || !parameters
                .params()
                .zip(forwarded.args())
                .all(|(parameter, argument)| forwards(&parameter, argument).is_some())
        {
            return None;
        }

        Some(Self {
            range,
            closure: node.text_range(),
        })
    }

    #[must_use]
    pub fn question(self, model: ForwardingModel) -> Ask {
        let want = match model {
            ForwardingModel::Conservative => Want::ForwardingClosure,
            ForwardingModel::Clippy => Want::ClippyForwardingClosure,
        };
        crate::ask(self.closure, want)
    }

    #[must_use]
    pub fn check(self, facts: &Facts, model: ForwardingModel) -> Option<Candidate> {
        let asked = self.question(model);
        facts.holds(asked.span, asked.want).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "redundant closure",
        })
    }
}
