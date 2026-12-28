use ra_ap_syntax::{
    ast::{self, HasArgList},
    AstNode,
};
use whippy_evidence::{Ask, Definition, Facts, Origin, Owner, Want};

pub(crate) fn ungroup(mut expr: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(paren) = expr {
        expr = paren.expr()?;
    }
    Some(expr)
}

#[derive(PartialEq, Eq)]
pub(crate) enum SmallInteger {
    Zero,
    One,
}

pub(crate) fn small_integer(expr: ast::Expr) -> Option<SmallInteger> {
    let ast::Expr::Literal(literal) = ungroup(expr)? else {
        return None;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return None;
    };
    let (_, digits, _) = number.split_into_parts();
    let mut digits = digits.bytes().filter(|&byte| byte != b'_');
    let last = digits.next_back()?;
    if !digits.all(|byte| byte == b'0') {
        return None;
    }
    match last {
        b'0' => Some(SmallInteger::Zero),
        b'1' => Some(SmallInteger::One),
        _ => None,
    }
}

pub(crate) fn method(expr: ast::Expr, name: &str) -> Option<ast::MethodCallExpr> {
    let ast::Expr::MethodCallExpr(call) = ungroup(expr)? else {
        return None;
    };
    (call.name_ref()?.text() == name).then_some(call)
}

pub(crate) fn one_argument(call: &ast::MethodCallExpr) -> Option<ast::Expr> {
    let mut args = call.arg_list()?.args();
    let argument = args.next()?;
    args.next().is_none().then_some(argument)
}

#[derive(Clone, Copy)]
pub(crate) enum Presence {
    Some,
    None,
}

impl Presence {
    pub(crate) fn of(call: &ast::MethodCallExpr) -> Option<Self> {
        if call.arg_list()?.args().next().is_some() {
            return None;
        }
        match call.name_ref()?.text() {
            "is_some" => Some(Self::Some),
            "is_none" => Some(Self::None),
            _ => None,
        }
    }
}

pub(crate) fn option_question(call: &ast::MethodCallExpr) -> Ask {
    crate::ask(call.syntax().text_range(), Want::Definition)
}

pub(crate) fn option_method(ask: Ask, facts: &Facts) -> bool {
    matches!(facts.definition(ask.span), Some(Definition::Method {
        owner: Owner::Inherent { origin: Origin::Builtin, path }, ..
    }) if path == "option::Option")
}
