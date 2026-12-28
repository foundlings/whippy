use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::inconsistent_struct_constructor",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[must_use]
pub fn check(
    expression: &ast::RecordExpr,
    resolve: impl FnOnce(&ast::Path) -> Option<ast::Struct>,
) -> Option<Candidate> {
    let list = expression.record_expr_field_list()?;
    let fields: Vec<_> = list.fields().collect();
    if fields.len() < 2
        || fields
            .iter()
            .any(|field| field.colon_token().is_some() || crate::conditional(field.syntax()))
    {
        return None;
    }
    let item = resolve(&expression.path()?)?;
    if crate::conditional(item.syntax()) || item.attrs().any(|attr| declaration_exempt(&attr)) {
        return None;
    }
    let ast::FieldList::RecordFieldList(declaration) = item.field_list()? else {
        return None;
    };
    let mut names = Vec::new();
    for field in declaration.fields() {
        if crate::conditional(field.syntax()) {
            return None;
        }
        let name = field.name()?;
        names.push(
            name.text()
                .strip_prefix("r#")
                .unwrap_or(name.text())
                .to_owned(),
        );
    }
    let mut previous = None;
    let mut inconsistent = false;
    for field in &fields {
        let ast::Expr::PathExpr(shorthand) = field.expr()? else {
            return None;
        };
        let name = shorthand.path()?.as_single_name_ref()?;
        let name = name.text().strip_prefix("r#").unwrap_or(name.text());
        let current = names.iter().position(|other| other == name)?;
        if previous == Some(current) {
            return None;
        }
        inconsistent |= previous.is_some_and(|index| index > current);
        previous = Some(current);
    }
    if !inconsistent {
        return None;
    }
    Some(Candidate {
        lint: &LINT,
        range: TextRange::new(
            fields.first()?.syntax().text_range().start(),
            fields.last()?.syntax().text_range().end(),
        ),
        message: "struct constructor field order is inconsistent with struct definition field order",
    })
}

fn declaration_exempt(attr: &ast::Attr) -> bool {
    let Some((level, tree)) = attr.as_simple_call() else {
        return false;
    };
    matches!(level.as_str(), "allow" | "expect")
        && crate::attribute_arguments::split(&tree).any(|argument| {
            let mut path = String::new();
            for part in argument {
                let Some(token) = part.as_token() else {
                    return false;
                };
                path.push_str(token.text());
            }
            matches!(
                path.as_str(),
                "clippy::inconsistent_struct_constructor" | "clippy::pedantic"
            )
        })
}

#[cfg(test)]
#[path = "tests/inconsistent_struct_constructor.rs"]
mod tests;
