use crate::string_sites::{fact, method, Site};
use ra_ap_syntax::{
    AstNode,
    ast::{self, HasArgList},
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
    let block = body.syntax();
    let statements = block
        .children()
        .filter(|child| child.kind() == ra_ap_syntax::SyntaxKind::LET_STMT)
        .collect::<Vec<_>>();
    if statements.len() != 1 {
        return None;
    }
    let statement_text = statements[0].text().to_string().replace(' ', "");
    let (alias, initializer) = statement_text
        .strip_prefix("let")?
        .strip_suffix(';')?
        .split_once('=')?;
    if alias.is_empty() || alias == "_" || alias.starts_with("mut") || initializer != parameter {
        return None;
    }
    let tail = block.children().find(|child| {
        matches!(
            child.kind(),
            ra_ap_syntax::SyntaxKind::PATH_EXPR
                | ra_ap_syntax::SyntaxKind::METHOD_CALL_EXPR
                | ra_ap_syntax::SyntaxKind::PREFIX_EXPR
                | ra_ap_syntax::SyntaxKind::CALL_EXPR
        )
    })?;
    let tail_text = tail.text().to_string().replace(' ', "");
    let alias_predicate = if all {
        tail_text == format!("{alias}.is_ascii()") || tail_text == format!("char::is_ascii(&{alias})")
    } else {
        tail_text == format!("!{alias}.is_ascii()") || tail_text == format!("!char::is_ascii(&{alias})")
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
