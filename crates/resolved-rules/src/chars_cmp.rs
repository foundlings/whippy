use crate::string_sites::{Site, fact, range, variant};
use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, BinaryOp, CmpOp, HasArgList},
};
use whippy_evidence::{StandardVariant, StringFact};

pub(crate) fn lower(
    node: &SyntaxNode,
    lint: &'static whippy_levels::Lint<'static>,
    iterator_name: &str,
) -> Option<Site> {
    let binary = ast::BinExpr::cast(node.clone())?;
    let BinaryOp::CmpOp(CmpOp::Eq { .. }) = binary.op_kind()? else {
        return None;
    };
    let (terminal_expr, some_expr) = if is_some(binary.rhs()?) {
        (binary.lhs()?, binary.rhs()?)
    } else {
        (binary.rhs()?, binary.lhs()?)
    };
    let some = ast::CallExpr::cast(some_expr.syntax().clone())?;
    let mut args = some.arg_list()?.args();
    let literal = ast::Literal::cast(args.next()?.syntax().clone())?;
    if args.next().is_some() || !matches!(literal.kind(), ast::LiteralKind::Char(_)) {
        return None;
    }
    let terminal = ast::MethodCallExpr::cast(terminal_expr.syntax().clone())?;
    if terminal.name_ref()?.text() != iterator_name || terminal.arg_list()?.args().next().is_some()
    {
        return None;
    }
    let chars = ast::MethodCallExpr::cast(terminal.receiver()?.syntax().clone())?;
    if chars.name_ref()?.text() != "chars" || chars.arg_list()?.args().next().is_some() {
        return None;
    }
    Some(Site::new(
        lint,
        range(&binary),
        "use a string prefix or suffix check",
        [
            fact(&chars, StringFact::StrMethod),
            fact(&terminal, StringFact::IteratorMethod),
            variant(&some, StandardVariant::OptionSome),
        ],
    ))
}

fn is_some(expr: ast::Expr) -> bool {
    matches!(expr, ast::Expr::CallExpr(call) if call.expr().is_some_and(|callee| callee.syntax().text().to_string().ends_with("Some")))
}
