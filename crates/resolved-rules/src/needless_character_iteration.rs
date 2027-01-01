use crate::string_sites::{fact, method, Site};
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList, HasName},
};
use ra_ap_syntax::TextRange;
use whippy_evidence::StringFact;

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::needless_character_iteration",
    groups: &["clippy::default", "clippy::suspicious"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.arg_list()?.args().count() != 1 {
        return None;
    }
    let chars = method(call.receiver()?, &["chars"], 0)?;
    let receiver = chars.receiver()?;
    let ast::Expr::ClosureExpr(closure) = call.arg_list()?.args().next()? else {
        return None;
    };
    let body = closure.body()?;
    let parameter = closure
        .param_list()?
        .params()
        .next()?
        .pat()?
        .syntax()
        .text()
        .to_string();
    let body_text = body.syntax().text().to_string().replace(' ', "");
    let all = call.name_ref()?.text() == "all";
    let direct = (all
        && (body_text == format!("{parameter}.is_ascii()")
            || body_text == format!("char::is_ascii(&{parameter})")))
        || (!all
            && (body_text == format!("!{parameter}.is_ascii()")
                || body_text == format!("!char::is_ascii(&{parameter})")));
    let span = TextRange::new(
        receiver.syntax().text_range().start(),
        call.syntax().text_range().end(),
    );
    let site = Site::new(
        &LINT,
        span,
        "checking if a string is ascii using iterators",
        [
            fact(&chars, StringFact::StringOrStrMethod),
            fact(&receiver, StringFact::StringLike),
        ],
    );
    if direct {
        return Some(site);
    }
    let ast::Expr::BlockExpr(block) = body else {
        return None;
    };
    let body = block.stmt_list()?;
    let mut statements = body.statements();
    let ast::Stmt::LetStmt(statement) = statements.next()? else {
        return None;
    };
    let ast::Pat::IdentPat(binding) = statement.pat()? else {
        return None;
    };
    if statements.next().is_some()
        || block.modifier().is_some()
        || binding.mut_token().is_some()
        || binding.ref_token().is_some()
        || binding.at_token().is_some()
        || statement.let_else().is_some()
        || statement.initializer()?.syntax().text() != parameter.as_str()
    {
        return None;
    }
    let alias = binding.name()?;
    let tail = body.tail_expr()?;
    let tail_text = tail.syntax().text().to_string().replace(' ', "");
    let alias_predicate = if all {
        tail_text == format!("{alias}.is_ascii()")
            || tail_text == format!("char::is_ascii(&{alias})")
    } else {
        tail_text == format!("!{alias}.is_ascii()")
            || tail_text == format!("!char::is_ascii(&{alias})")
    };
    let replacement = format!(
        "{}{receiver}.is_ascii()",
        if all { "" } else { "!" },
        receiver = receiver.syntax().text()
    );
    alias_predicate.then(|| site.with_machine_edit(span, replacement))
}

#[cfg(test)]
#[path = "tests/needless_character_iteration.rs"]
mod tests;
