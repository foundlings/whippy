//! Prefer Display on path and OS string operands with a display adapter.
use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasAttrs};
use whippy_evidence::{FormatCapture, FormattingTrait};
use whippy_levels::{Level, Lint};

use crate::{
    format_calls::{Check, Format},
    format_template::Value,
};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::unnecessary_debug_formatting",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub(crate) fn collect(
    call: &ast::MacroCall,
    name: &str,
    format: &Format<'_>,
    checks: &mut Vec<Check>,
) {
    let Some(message) = message(name) else {
        return;
    };
    if !format
        .template
        .placeholders
        .iter()
        .any(|field| field.formatting == Some(FormattingTrait::Debug))
        || call
            .syntax()
            .ancestors()
            .filter_map(ast::Fn::cast)
            .any(|function| {
                function
                    .attrs()
                    .any(|attr| attr.simple_name().as_deref() == Some("test"))
            })
    {
        return;
    }
    for field in &format.template.placeholders {
        if field.formatting != Some(FormattingTrait::Debug)
            || (name == "anyhow" && !matches!(field.value, Value::Capture(_)))
        {
            continue;
        }
        let Some(ask) = format.type_of(&field.value, FormatCapture::DebugDisplay) else {
            continue;
        };
        checks.push(Check {
            lint: &LINT,
            message,
            range: TextRange::new(ask.span.start.into(), ask.span.end.into()),
            evidence: Some(ask),
        });
    }
}

fn message(name: &str) -> Option<&'static str> {
    macro_rules! message {
        ($name:literal) => {
            concat!("unnecessary `Debug` formatting in `", $name, "!` args")
        };
    }
    Some(match name {
        "format" => message!("format"),
        "format_args" => message!("format_args"),
        "print" => message!("print"),
        "println" => message!("println"),
        "eprint" => message!("eprint"),
        "eprintln" => message!("eprintln"),
        "write" => message!("write"),
        "writeln" => message!("writeln"),
        "anyhow" => message!("anyhow"),
        _ => return None,
    })
}

#[cfg(test)]
#[path = "tests/unnecessary_debug_formatting.rs"]
mod tests;
