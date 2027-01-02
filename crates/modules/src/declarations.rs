use std::path::PathBuf;
use ra_ap_syntax::{
    AstNode, TextRange,
    ast::{self, HasAttrs, HasModuleItem, HasName},
};
use whippy_attributes::Attributes;
use whippy_source::{Parsed, SyntaxKey};
use crate::ModuleName;

pub(crate) struct File<F> {
    pub facts: std::sync::Arc<F>,
    pub key: SyntaxKey,
    pub attrs: Attributes<Override>,
    pub modules: Vec<Declaration>,
}

pub(crate) struct Declaration {
    pub name: ModuleName,
    pub range: TextRange,
    pub attrs: Attributes<Override>,
    pub body: Body,
}

pub(crate) enum Body {
    Inline(Vec<Declaration>),
    External,
}

pub(crate) struct Override {
    pub range: TextRange,
    pub path: Result<PathBuf, TextRange>,
}

fn override_path(meta: ast::Meta) -> Option<Override> {
    if meta.simple_name().as_deref() != Some("path") {
        return None;
    }
    let range = meta.syntax().text_range();
    let path = (|| {
        let ast::Meta::KeyValueMeta(pair) = meta else {
            return Err(range);
        };
        let Some(ast::Expr::Literal(literal)) = pair.expr() else {
            return Err(range);
        };
        let ast::LiteralKind::String(value) = literal.kind() else {
            return Err(range);
        };
        value
            .value()
            .map(|path| PathBuf::from(path.as_ref()))
            .map_err(|_escape| range)
    })();
    Some(Override { range, path })
}

fn declarations(items: &impl HasModuleItem) -> Vec<Declaration> {
    items
        .items()
        .filter_map(|item| {
            let ast::Item::Module(module) = item else {
                return None;
            };
            let name = module.name()?;
            let name = ModuleName(name.text().trim_start_matches("r#").to_owned());
            let attrs = Attributes::lower(ast::attrs_including_inner(&module), override_path);
            let body = match module.item_list() {
                None => Body::External,
                Some(list) => Body::Inline(declarations(&list)),
            };
            Some(Declaration {
                name,
                attrs,
                body,
                range: module.syntax().text_range(),
            })
        })
        .collect()
}

pub(crate) fn extract<F: crate::Extract>(parsed: &Parsed<'_>) -> File<F> {
    extract_with(parsed, F::extract)
}

pub(crate) fn extract_snapshot<F: crate::Extract>(parsed: &Parsed<'_>) -> File<F> {
    extract_with(parsed, F::extract_snapshot)
}

fn extract_with<F: crate::Extract>(
    parsed: &Parsed<'_>,
    extract_facts: fn(&Parsed<'_>) -> F,
) -> File<F> {
    File {
        facts: std::sync::Arc::new(extract_facts(parsed)),
        key: parsed.key,
        attrs: Attributes::lower(parsed.file.attrs(), override_path),
        modules: declarations(&parsed.file),
    }
}
