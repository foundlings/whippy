use crate::exhaustive_items::Site;
use ra_ap_syntax::{AstNode, SyntaxNode, ast};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::exhaustive_structs",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    let item = ast::Struct::cast(node.clone())?;
    use crate::exhaustive_items::public_unconditional;
    match item.field_list() {
        Some(ast::FieldList::RecordFieldList(list))
            if !list
                .fields()
                .all(|f| public_unconditional(&f) && f.eq_token().is_none()) =>
        {
            return None;
        },
        Some(ast::FieldList::TupleFieldList(list))
            if !list.fields().all(|f| public_unconditional(&f)) =>
        {
            return None;
        },
        _ => {},
    }
    Site::exported_candidate(&item, &LINT, "exported structs should not be exhaustive")
}
