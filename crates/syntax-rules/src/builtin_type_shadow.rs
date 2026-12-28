use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::builtin_type_shadow",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let parameter = ast::TypeParam::cast(node.clone())?;
    let name = parameter.name()?.ident_token()?;
    if !matches!(
        name.text(),
        "bool"
            | "char"
            | "str"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
            | "f32"
            | "f64"
    ) {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: name.text_range(),
        message: "generic parameter shadows a built-in type",
    })
}

#[cfg(test)]
#[path = "tests/builtin_type_shadow.rs"]
mod tests;
