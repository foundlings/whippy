use ra_ap_syntax::{AstNode, NodeOrToken, SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::default_union_representation",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn check(node: &SyntaxNode) -> Option<Candidate> {
    let union = ast::Union::cast(node.clone())?;
    if has_allow(node) || has_c_repr(node) {
        return None;
    }
    let fields = union.record_field_list()?.fields();
    let nonzero = fields
        .filter(|field| !crate::has_cfg_attribute(field.syntax()))
        .filter_map(|field| field.ty())
        .filter(|ty| proven_nonzero(ty))
        .take(2)
        .count();
    if nonzero < 2 {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: crate::item_span(node)?,
        message: "union has the default representation",
    })
}

fn has_allow(node: &SyntaxNode) -> bool {
    node.children()
        .filter_map(ast::Attr::cast)
        .any(|attr| {
            let Some((name, args)) = attr.as_simple_call() else {
                return false;
            };
            name == "allow"
                && crate::attribute_arguments::split(&args)
                    .any(|argument| {
                        argument.iter().map(NodeOrToken::text).collect::<String>() == LINT.name
                    })
        })
}

fn has_c_repr(node: &SyntaxNode) -> bool {
    node.children()
        .filter_map(ast::Attr::cast)
        .filter_map(|attr| attr.as_simple_call())
        .filter(|(name, _)| name == "repr")
        .any(|(_, args)| {
            crate::attribute_arguments::split(&args)
                .any(|argument| argument.iter().any(|part| part.text() == "C"))
        })
}

fn proven_nonzero(ty: &ast::Type) -> bool {
    match ty {
        ast::Type::ArrayType(array) => {
            let Some(element) = array.ty() else {
                return false;
            };
            let Some(length) = array.const_arg().and_then(|argument| argument.expr()) else {
                return false;
            };
            positive_integer(&length) && proven_nonzero(&element)
        },
        ast::Type::PathType(path) => {
            let Some(path) = path.path() else {
                return false;
            };
            if path.qualifier().is_some() || path.coloncolon_token().is_some() {
                return false;
            }
            let Some(segment) = path.segment() else {
                return false;
            };
            let Some(name) = segment.name_ref() else {
                return false;
            };
            matches!(
                name.text(),
                "u8" | "u16" | "u32" | "u64" | "u128" | "usize" | "i8" | "i16"
                    | "i32" | "i64" | "i128" | "isize" | "f32" | "f64" | "bool" | "char"
            )
        },
        _ => false,
    }
}

fn positive_integer(expression: &ast::Expr) -> bool {
    let ast::Expr::Literal(literal) = expression else {
        return false;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return false;
    };
    let (prefix, digits, suffix) = number.split_into_parts();
    if !matches!(suffix, "" | "usize") {
        return false;
    }
    let radix = match prefix {
        "0x" => 16,
        "0o" => 8,
        "0b" => 2,
        _ => 10,
    };
    u128::from_str_radix(&digits.replace('_', ""), radix).is_ok_and(|value| value > 0)
}

#[cfg(test)]
#[path = "tests/default_union_representation.rs"]
mod tests;
