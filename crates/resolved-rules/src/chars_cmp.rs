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
    if !matches!(binary.op_kind()?, BinaryOp::CmpOp(CmpOp::Eq { .. })) {
        return None;
    }
    let lhs = binary.lhs()?;
    let rhs = binary.rhs()?;
    let (terminal_expr, some_expr) = if is_some(&lhs) {
        (rhs, lhs)
    } else if is_some(&rhs) {
        (lhs, rhs)
    } else if ast::MethodCallExpr::can_cast(lhs.syntax().kind()) {
        (lhs, rhs)
    } else {
        (rhs, lhs)
    };
    let terminal = ast::MethodCallExpr::cast(terminal_expr.syntax().clone())?;
    let terminal_id = terminal.name_ref()?;
    let terminal_name = terminal_id.text();
    let (iterator, some) =
        if terminal_name == iterator_name && terminal.arg_list()?.args().next().is_none() {
            let some = ast::CallExpr::cast(some_expr.syntax().clone())?;
            let mut args = some.arg_list()?.args();
            let literal = args.next()?;
            if args.next().is_some() || !is_char(&literal) {
                return None;
            }
            (terminal.clone(), Some(some))
        } else if terminal_name == "unwrap" && terminal.arg_list()?.args().next().is_none() {
            let iterator = ast::MethodCallExpr::cast(terminal.receiver()?.syntax().clone())?;
            if iterator.name_ref()?.text() != iterator_name
                || iterator.arg_list()?.args().next().is_some()
            {
                return None;
            }
            let literal = if is_char(&binary.lhs()?) {
                binary.lhs()?
            } else {
                binary.rhs()?
            };
            if !is_char(&literal) {
                return None;
            }
            (iterator, None)
        } else {
            return None;
        };
    let chars = ast::MethodCallExpr::cast(iterator.receiver()?.syntax().clone())?;
    if chars.name_ref()?.text() != "chars" || chars.arg_list()?.args().next().is_some() {
        return None;
    }
    let mut requirements = vec![
        fact(&chars, StringFact::StrMethod),
        fact(&iterator, StringFact::IteratorMethod),
    ];
    if let Some(some) = some.as_ref() {
        requirements.push(variant(some, StandardVariant::OptionSome));
    }
    Some(Site::new(
        lint,
        range(&terminal),
        "use a string prefix or suffix check",
        requirements,
    ))
}

fn is_char(expr: &ast::Expr) -> bool {
    ast::Literal::cast(expr.syntax().clone())
        .is_some_and(|literal| matches!(literal.kind(), ast::LiteralKind::Char(_)))
}

fn is_some(expr: &ast::Expr) -> bool {
    matches!(expr, ast::Expr::CallExpr(call) if call.expr().is_some_and(|callee| callee.syntax().text().to_string().ends_with("Some")))
}
