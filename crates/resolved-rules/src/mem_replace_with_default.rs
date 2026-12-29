use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
};
use whippy_evidence::StandardItem;
use crate::memory_init::Site;
pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::mem_replace_with_default",
    groups: &["clippy::style", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};
#[must_use]
pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Site> {
    if !crate::written_msrv::supports_at(node, (1, 40)) {
        return None;
    }
    let call = ast::CallExpr::cast(node.clone())?;
    if call
        .syntax()
        .parent()
        .is_some_and(|parent| ast::ExprStmt::can_cast(parent.kind()))
    {
        return None;
    }
    let list = call.arg_list()?;
    let mut args = list.args();
    let _dest = args.next()?;
    let src = args.next()?;
    if args.next().is_some() {
        return None;
    }
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    if path.path()?.segment()?.name_ref()?.text() != "replace" {
        return None;
    }
    let mut site = Site::new(
        &LINT,
        node.text_range(),
        "replacing a value of type `T` with `T::default()`",
    );
    site.standard(
        call.expr()?.syntax().text_range(),
        StandardItem::MemoryReplace,
    );
    if let ast::Expr::TupleExpr(tuple) = src {
        let mut has_empty_vector = false;
        for field in tuple.fields() {
            let value = ReplacementValue::lower(&field)?;
            has_empty_vector |= matches!(value, ReplacementValue::EmptyVector);
            value.ask(&field, &mut site);
        }
        if !has_empty_vector {
            return None;
        }
    } else {
        ReplacementValue::lower(&src)?.ask(&src, &mut site);
    }
    Some(site)
}

enum ReplacementValue {
    Constructor,
    Borrow,
    EmptyVector,
}

impl ReplacementValue {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "only written values with an existing default proof are candidates"
    )]
    fn lower(expression: &ast::Expr) -> Option<Self> {
        match expression {
            ast::Expr::CallExpr(call)
                if call.arg_list()?.args().next().is_none()
                    && matches!(call.expr()?, ast::Expr::PathExpr(_)) =>
            {
                Some(Self::Constructor)
            },
            ast::Expr::Literal(literal)
                if matches!(literal.kind(), ast::LiteralKind::String(_)) =>
            {
                Some(Self::Borrow)
            },
            ast::Expr::RefExpr(reference)
                if reference.mut_token().is_none() && reference.raw_token().is_none() =>
            {
                let ast::Expr::ArrayExpr(array) = reference.expr()? else {
                    return None;
                };
                let ast::ArrayExprKind::ElementList(mut items) = array.kind() else {
                    return None;
                };
                items.next().is_none().then_some(Self::Borrow)
            },
            ast::Expr::MacroExpr(expression) => {
                let tree = expression.macro_call()?.token_tree()?;
                (tree
                    .syntax()
                    .children_with_tokens()
                    .filter(|part| !part.kind().is_trivia())
                    .count()
                    == 2)
                    .then_some(Self::EmptyVector)
            },
            _ => None,
        }
    }

    fn ask(self, expression: &ast::Expr, site: &mut Site) {
        let range = expression.syntax().text_range();
        match self {
            Self::Constructor => site.default_equivalent(range),
            Self::Borrow => site.default_equivalent_borrow(range),
            Self::EmptyVector => site.empty_vector(range),
        }
    }
}

#[cfg(test)]
#[path = "tests/mem_replace_with_default.rs"]
mod tests;
