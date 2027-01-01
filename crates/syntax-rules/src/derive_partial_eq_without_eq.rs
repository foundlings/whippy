//! Direct field types for which deriving Eq adds enough bounds.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasAttrs, HasGenericParams, HasName, HasVisibility},
};
use std::collections::HashSet;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::derive_partial_eq_without_eq",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

#[derive(Default)]
pub struct ManualEquality {
    implemented: HashSet<String>,
    shadowed_string: bool,
}

fn path_name(ty: ast::Type) -> Option<ast::NameRef> {
    let ast::Type::PathType(path) = ty else {
        return None;
    };
    path.path()?.segment()?.name_ref()
}

impl ManualEquality {
    #[must_use]
    pub fn collect(root: &SyntaxNode) -> Self {
        let mut result = Self::default();
        for node in root.descendants() {
            if let Some(implementation) = ast::Impl::cast(node.clone()) {
                if let Some(name) = implementation.trait_().and_then(path_name)
                    && matches!(name.text(), "Eq" | "PartialEq")
                    && let Some(target) = implementation.self_ty().and_then(path_name)
                {
                    result.implemented.insert(target.text().to_owned());
                }
            } else if !result.shadowed_string {
                result.shadowed_string = ast::Adt::cast(node.clone())
                    .and_then(|item| item.name())
                    .or_else(|| ast::TypeAlias::cast(node.clone()).and_then(|item| item.name()))
                    .is_some_and(|name| name.text() == "String")
                    || (ast::Use::can_cast(node.kind())
                        && node.text().to_string().contains("String"));
            }
        }
        result
    }
}

fn derive_span(item: &ast::Adt) -> Option<TextRange> {
    let mut partial = None;
    for attr in item.attrs() {
        if matches!(
            attr.simple_name().as_deref(),
            Some("non_exhaustive" | "cfg_attr")
        ) {
            return None;
        }
        let Some((name, tree)) = attr.as_simple_call() else {
            continue;
        };
        if name != "derive" {
            continue;
        }
        for element in tree.syntax().children_with_tokens() {
            let token = element.into_token()?;
            if token.kind().is_trivia() {
                continue;
            }
            match token.text() {
                "Eq" | ":" | "::" => return None,
                "PartialEq" => {
                    if partial.replace(token.text_range()).is_some() {
                        return None;
                    }
                },
                _ => {},
            }
        }
    }
    partial
}

#[must_use]
pub fn check(node: &SyntaxNode, manual: &ManualEquality) -> Option<Candidate> {
    if !ast::Adt::can_cast(node.kind()) {
        return None;
    }
    let item = ast::Adt::cast(node.clone())?;
    if matches!(item, ast::Adt::Union(_))
        || item.visibility()?.visibility_inner().is_some()
        || manual.implemented.contains(item.name()?.text())
    {
        return None;
    }
    let range = derive_span(&item)?;
    let params: HashSet<_> = item
        .generic_param_list()
        .into_iter()
        .flat_map(|list| list.generic_params())
        .filter_map(|param| match param {
            ast::GenericParam::TypeParam(ty) => Some(ty.name()?.text().to_owned()),
            ast::GenericParam::ConstParam(_) | ast::GenericParam::LifetimeParam(_) => None,
        })
        .collect();
    for field in node.descendants() {
        if ast::Attr::cast(field.clone()).is_some_and(|attr| {
            matches!(
                attr.simple_name().as_deref(),
                Some("non_exhaustive" | "cfg_attr")
            )
        }) {
            return None;
        }
        let ty = if let Some(record) = ast::RecordField::cast(field.clone()) {
            record.ty()?
        } else if let Some(tuple) = ast::TupleField::cast(field) {
            tuple.ty()?
        } else {
            continue;
        };
        let text = ty.syntax().text().to_string();
        if !matches!(
            text.as_str(),
            "bool"
                | "char"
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
                | "std::string::String"
                | "alloc::string::String"
                | "()"
        ) && !(text == "String" && !manual.shadowed_string)
            && !params.contains(&text)
        {
            return None;
        }
    }
    Some(Candidate {
        lint: &LINT,
        range,
        message: "you are deriving `PartialEq` and can implement `Eq`",
    })
}
