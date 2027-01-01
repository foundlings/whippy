//! Public records with equality-safe fields can derive `Eq` beside `PartialEq`.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::{HasAttrs, HasGenericParams, HasName}};
use std::collections::HashSet;
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::derive_partial_eq_without_eq",
    groups: &["clippy::style", "clippy::all"],
    default: Level::Warn,
};

pub struct Finding {
    pub candidate: Candidate,
    pub edit: whippy_resolved_rules::SourceEdit,
}

#[derive(Default)]
pub struct ManualEquality(HashSet<String>);

impl ManualEquality {
    pub fn collect(root: &SyntaxNode) -> Self {
        let mut names = HashSet::new();
        for implementation in root.descendants().filter_map(ast::Impl::cast) {
            let Some(trait_type) = implementation.trait_() else { continue };
            let Some(path) = ast::PathType::cast(trait_type) else { continue };
            let Some(name) = implementation.self_ty().and_then(|ty| ast::PathType::cast(ty.syntax().clone()))
                .and_then(|ty| ty.path()).and_then(|path| path.segment()).and_then(|segment| segment.name_ref()) else { continue };
            let Some(trait_name) = path.path().and_then(|path| path.segment()).and_then(|segment| segment.name_ref()) else { continue };
            if matches!(trait_name.text().as_str(), "Eq" | "PartialEq") {
                names.insert(name.text().to_string());
            }
        }
        Self(names)
    }
}

#[must_use]
pub fn check(node: &SyntaxNode, source: &str, manual: &ManualEquality) -> Option<Finding> {
    let item = ast::Struct::cast(node.clone()).map(Item::Struct)
        .or_else(|| ast::Enum::cast(node.clone()).map(Item::Enum))?;
    let (attrs, visibility, fields, start, name, generic_names) = item.parts();
    if !visibility || attrs.iter().any(|a| a.simple_name().as_deref() == Some("non_exhaustive"))
        || !attrs.iter().any(|a| a.simple_name().as_deref() == Some("derive"))
    { return None; }
    if manual.0.contains(&name) { return None; }
    let derive = attrs.iter().find(|a| a.simple_name().as_deref() == Some("derive"))?;
    let text = derive.syntax().text().to_string();
    if !text.contains("PartialEq") || text.contains("Eq") { return None; }
    if fields.iter().any(|ty| !eq_field(ty, &generic_names)) { return None; }
    let partial = source[start.start().into()..start.end().into()].find("PartialEq")?;
    let begin = start.start() + ra_ap_syntax::TextSize::from(partial as u32);
    let range = TextRange::new(begin, begin + ra_ap_syntax::TextSize::from(9));
    Some(Finding {
        candidate: Candidate { lint: &LINT, range, message: "you are deriving `PartialEq` and can implement `Eq`" },
        edit: whippy_resolved_rules::SourceEdit { range, replacement: "PartialEq, Eq".to_owned() },
    })
}

enum Item { Struct(ast::Struct), Enum(ast::Enum) }
impl Item {
    fn parts(self) -> (Vec<ast::Attr>, bool, Vec<String>, TextRange, String, HashSet<String>) {
        match self {
            Self::Struct(item) => {
                let fields = item.field_list().into_iter().flat_map(|list| list.fields()).filter_map(|f| f.ty().map(|t| t.syntax().text().to_string())).collect();
                let name = item.name()?.text().to_string();
                let generic_names = item.generic_param_list().into_iter().flat_map(|list| list.type_params()).filter_map(|param| param.name()).map(|name| name.text().to_string()).collect();
                (item.attrs().collect(), item.visibility().is_some(), fields, item.syntax().text_range(), name, generic_names)
            }
            Self::Enum(item) => {
                let fields = item.variant_list().into_iter().flat_map(|list| list.variants()).flat_map(|v| v.field_list()).flat_map(|list| list.fields()).filter_map(|f| f.ty().map(|t| t.syntax().text().to_string())).collect();
                let name = item.name()?.text().to_string();
                let generic_names = item.generic_param_list().into_iter().flat_map(|list| list.type_params()).filter_map(|param| param.name()).map(|name| name.text().to_string()).collect();
                (item.attrs().collect(), item.visibility().is_some(), fields, item.syntax().text_range(), name, generic_names)
            }
        }
    }
}
fn eq_field(ty: &str, generic_names: &HashSet<String>) -> bool {
    let t = ty.trim();
    matches!(t, "bool"|"char"|"u8"|"u16"|"u32"|"u64"|"u128"|"usize"|"i8"|"i16"|"i32"|"i64"|"i128"|"isize"|"String"|"std::string::String"|"alloc::string::String"|"()")
        || generic_names.contains(t)
}
