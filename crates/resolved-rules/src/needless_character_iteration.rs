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
    let valid = (all
        && (body_text == format!("{parameter}.is_ascii()")
            || body_text == format!("char::is_ascii(&{parameter})")))
        || (!all
            && (body_text == format!("!{parameter}.is_ascii()")
                || body_text == format!("!char::is_ascii(&{parameter})")));
    let span = TextRange::new(
        receiver.syntax().text_range().start(),
        call.syntax().text_range().end(),
    );
    valid.then(|| {
        Site::new(
            &LINT,
            span,
            "checking if a string is ASCII using iterators",
            [
                fact(&chars, StringFact::StringOrStrMethod),
                fact(&receiver, StringFact::StringLike),
            ],
        )
    })
}

#[cfg(test)]
#[path = "tests/needless_character_iteration.rs"]
mod tests;
