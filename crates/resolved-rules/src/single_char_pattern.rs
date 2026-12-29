use crate::string_sites::{Site, fact, peel, range};
use ra_ap_syntax::ast::{self, HasArgList};
use whippy_evidence::StringFact;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::single_char_pattern",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub(crate) fn lower(call: &ast::MethodCallExpr, name: &str) -> Option<Site> {
    let (position, arity) = match name {
        "splitn" | "rsplitn" => (1, 2),
        "replace" => (0, 2),
        "replacen" => (0, 3),
        "contains" | "starts_with" | "ends_with" | "find" | "rfind" | "split"
        | "split_inclusive" | "rsplit" | "split_terminator" | "rsplit_terminator"
        | "split_once" | "rsplit_once" | "matches" | "rmatches" | "match_indices"
        | "rmatch_indices" | "trim_start_matches" | "trim_end_matches" => (0, 1),
        _ => return None,
    };
    let arguments = call.arg_list()?;
    if arguments.args().count() != arity {
        return None;
    }
    let argument = arguments.args().nth(position)?;
    let location = range(&argument);
    let ast::Expr::Literal(literal) = peel(argument)? else {
        return None;
    };
    let ast::LiteralKind::String(token) = literal.kind() else {
        return None;
    };
    matches!(token.value(), Ok(value) if value.len() == 1).then(|| {
        Site::new(
            &LINT,
            location,
            "single-character string constant used as pattern",
            [fact(call, StringFact::StrMethod)],
        )
    })
}
