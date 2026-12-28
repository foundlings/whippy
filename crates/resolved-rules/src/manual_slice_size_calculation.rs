use ra_ap_syntax::ast::HasName as _;
use crate::ask;
use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, TextRange, ast, ast::HasArgList, ast::HasGenericArgs,
};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, StandardItem, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_slice_size_calculation",
    groups: &["clippy::complexity", "clippy::default", "clippy::all"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    size_of: TextRange,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let product = ast::BinExpr::cast(node.clone())?;
        if product.op_kind()? != ast::BinaryOp::ArithOp(ast::ArithOp::Mul) {
            return None;
        }
        let left = product.lhs()?;
        let right = product.rhs()?;
        let (receiver, size) = match (
            slice_len(&left),
            size_of(&left),
            slice_len(&right),
            size_of(&right),
        ) {
            (Some(receiver), None, None, Some(size)) => (receiver, size),
            (None, Some(size), Some(receiver), None) => (receiver, size),
            _ => return None,
        };
        if (in_const_context(node) && !crate::written_msrv::supports_at(node, (1, 85)))
            || direct_slice_parameter(node, &receiver).as_deref() != Some(size.element.as_str())
        {
            return None;
        }
        Some(Self {
            range: node.text_range(),
            size_of: size.range,
        })
    }

    pub fn ask(&self) -> whippy_evidence::Ask {
        ask(self.size_of, Want::StandardItem(StandardItem::SizeOf))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        facts
            .holds(
                crate::span(self.size_of),
                Want::StandardItem(StandardItem::SizeOf),
            )
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "manual slice size calculation",
            })
    }
}

fn in_const_context(node: &SyntaxNode) -> bool {
    node.ancestors().any(|parent| {
        matches!(
            parent.kind(),
            SyntaxKind::CONST
                | SyntaxKind::STATIC
                | SyntaxKind::CONST_ARG
                | SyntaxKind::ARRAY_TYPE
                | SyntaxKind::VARIANT
        ) || ast::Fn::cast(parent.clone()).is_some_and(|function| function.const_token().is_some())
            || ast::BlockExpr::cast(parent.clone())
                .is_some_and(|block| block.const_token().is_some())
            || ast::ClosureExpr::cast(parent.clone())
                .is_some_and(|closure| closure.const_token().is_some())
    })
}

fn slice_len(expression: &ast::Expr) -> Option<ast::Expr> {
    let ast::Expr::MethodCallExpr(call) = expression else {
        return None;
    };
    (call.name_ref()?.text() == "len" && call.arg_list()?.args().next().is_none())
        .then(|| call.receiver())?
}

struct SizeOf {
    range: TextRange,
    element: String,
}

fn size_of(expression: &ast::Expr) -> Option<SizeOf> {
    let ast::Expr::CallExpr(call) = expression else {
        return None;
    };
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    if !path
        .path()?
        .segment()?
        .name_ref()
        .is_some_and(|name| name.text() == "size_of")
    {
        return None;
    }
    let generic = path.path()?.segment()?.generic_arg_list()?;
    let mut arguments = generic.generic_args();
    let ast::GenericArg::TypeArg(element) = arguments.next()? else {
        return None;
    };
    let element = element.ty()?;
    arguments.next().is_none().then(|| SizeOf {
        range: path.syntax().text_range(),
        element: element.syntax().text().to_string(),
    })
}

fn direct_slice_parameter(node: &SyntaxNode, receiver: &ast::Expr) -> Option<String> {
    let ast::Expr::PathExpr(path) = receiver else {
        return None;
    };
    let Some(name) = path.path().and_then(|path| path.as_single_name_ref()) else {
        return None;
    };
    node.ancestors().find_map(ast::Fn::cast).and_then(|function| {
        function
            .param_list()
            .into_iter()
            .flat_map(|list| list.params())
            .find_map(|parameter| {
                let ast::Type::RefType(reference) = parameter.ty()? else {
                    return None;
                };
                if !matches!(parameter.pat(), Some(ast::Pat::IdentPat(binding)) if binding.name().is_some_and(|binding_name| binding_name.text() == name.text())) {
                    return None;
                }
                let ast::Type::SliceType(slice) = reference.ty()? else {
                    return None;
                };
                Some(slice.ty()?.syntax().text().to_string())
            })
    })
}

#[cfg(test)]
#[path = "tests/manual_slice_size_calculation.rs"]
mod tests;
