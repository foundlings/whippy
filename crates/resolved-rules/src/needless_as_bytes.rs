use crate::string_sites::{method, peel, range, fact, Site};
use ra_ap_syntax::{AstNode, Edition, TextRange, ast, ast::HasArgList};
use whippy_evidence::{MacroOperand, StringFact};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::needless_as_bytes",
    groups: &["clippy::complexity", "clippy::all", "clippy::default"],
    default: whippy_levels::Level::Warn,
};

pub(crate) fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    if call.arg_list()?.args().next().is_some() {
        return None;
    }
    let bytes = method(call.receiver()?, &["as_bytes", "bytes"], 0)?;
    let receiver = peel(bytes.receiver()?)?;
    if matches!(receiver, ast::Expr::MacroExpr(_)) {
        return None;
    }
    Some(Site::new(
        &LINT,
        range(call),
        "needless byte conversion before measuring a string",
        [
            fact(&bytes, StringFact::StringOrStrMethod),
            fact(&receiver, StringFact::StringLike),
            fact(call, StringFact::ByteLength),
        ],
    ))
}

pub(crate) fn lower_macro(call: &ast::MacroCall) -> Vec<Option<Site>> {
    let Some(name) = call
        .path()
        .and_then(|path| path.segment())
        .and_then(|segment| segment.name_ref())
    else {
        return Vec::new();
    };
    if name.text() != "println" {
        return Vec::new();
    }
    let Some(tree) = call.token_tree() else {
        return Vec::new();
    };
    let base = tree.syntax().text_range().start();
    let parsed = ast::Expr::parse(&format!("f{}", tree.syntax().text()), Edition::CURRENT);
    if !parsed.errors().is_empty() {
        return Vec::new();
    }
    let ast::Expr::CallExpr(wrapper) = parsed.tree() else {
        return Vec::new();
    };
    let Some(arguments) = wrapper.arg_list() else {
        return Vec::new();
    };
    arguments
        .args()
        .skip(1)
        .flat_map(|argument| {
            argument
                .syntax()
                .descendants()
                .filter_map(ast::MethodCallExpr::cast)
                .filter_map(|outer| macro_site(call, base, outer))
                .map(Some)
                .collect::<Vec<_>>()
        })
        .collect()
}

fn mapped(range: TextRange, base: ra_ap_syntax::TextSize) -> Option<TextRange> {
    range.checked_sub(1.into())?.checked_add(base)
}

fn macro_site(
    macro_call: &ast::MacroCall,
    base: ra_ap_syntax::TextSize,
    outer: ast::MethodCallExpr,
) -> Option<Site> {
    if outer.arg_list()?.args().next().is_some() {
        return None;
    }
    let name = outer.name_ref()?.text();
    if !matches!(name, "len" | "is_empty") {
        return None;
    }
    let bytes = method(outer.receiver()?, &["as_bytes", "bytes"], 0)?;
    let receiver = peel(bytes.receiver()?)?;
    if matches!(receiver, ast::Expr::MacroExpr(_)) {
        return None;
    }
    let range = mapped(outer.syntax().text_range(), base)?;
    let bytes_range = mapped(bytes.syntax().text_range(), base)?;
    let receiver_range = mapped(receiver.syntax().text_range(), base)?;
    Some(Site::new(
        &LINT,
        range,
        "needless byte conversion before measuring a string",
        [
            crate::string_sites::Requirement::MacroOperand(
                macro_call.syntax().text_range(),
                MacroOperand::StandardPrintln,
            ),
            crate::string_sites::Requirement::Fact(bytes_range, StringFact::StringOrStrMethod),
            crate::string_sites::Requirement::Fact(receiver_range, StringFact::StringLike),
            crate::string_sites::Requirement::Fact(range, StringFact::ByteLength),
        ],
    ))
}

#[cfg(test)]
#[path = "tests/needless_as_bytes.rs"]
mod tests;
