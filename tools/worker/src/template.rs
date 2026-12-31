//! Only report tokens verified against the selected local declarative definition.
use ra_ap_hir::{HirFileId, Semantics};
use ra_ap_hir_expand::files::InMacroFile;
use ra_ap_ide_db::RootDatabase;
use ra_ap_syntax::{AstNode, SyntaxToken, ast};
use ra_ap_vfs::FileId;
use whippy_evidence::{Span, TemplateField};

#[derive(Clone, Copy)]
pub struct Selection {
    pub casts: bool,
    pub fields: bool,
    pub arithmetic: bool,
}

impl Selection {
    pub fn any(self) -> bool {
        self.casts || self.fields || self.arithmetic
    }

    pub fn nested(self, call: &ast::MacroCall) -> Self {
        Self {
            casts: self.casts && !Scope::Cast.generated(call.syntax()),
            fields: self.fields && !Scope::Field.generated(call.syntax()),
            arithmetic: self.arithmetic,
        }
    }
}

pub enum Scope {
    Cast,
    Field,
}

impl Scope {
    /// The caller checks source scopes. An expansion can add a lint level that
    /// has no source scope frame, so those templates require more policy evidence.
    pub fn generated(self, node: &ra_ap_syntax::SyntaxNode) -> bool {
        node.ancestors()
            .flat_map(|node| node.children().filter_map(ast::Attr::cast))
            .filter(|attr| {
                matches!(
                    attr.simple_name().as_deref(),
                    Some("allow" | "expect" | "warn" | "deny" | "forbid" | "cfg_attr")
                )
            })
            .any(|attr| {
                attr.syntax().descendants_with_tokens().any(|element| {
                    element.as_token().is_some_and(|token| {
                        token.text() == "warnings"
                            || match self {
                                Scope::Cast => matches!(
                                    token.text(),
                                    "cast_lossless"
                                        | "cast_possible_truncation"
                                        | "cast_sign_loss"
                                        | "pedantic"
                                ),
                                Scope::Field => matches!(
                                    token.text(),
                                    "redundant_field_names" | "style" | "all"
                                ),
                            }
                    })
                })
            })
    }
}

pub fn mapped(
    sema: &Semantics<'_, RootDatabase>,
    file: FileId,
    template: &ast::TokenTree,
    token: &SyntaxToken,
) -> Option<SyntaxToken> {
    let HirFileId::MacroFile(expansion) = sema.hir_file_for(&token.parent()?) else {
        return None;
    };
    let (mapped, _) =
        InMacroFile::new(expansion, token.text_range().start()).original_file_range(sema.db);
    if mapped.file_id.file_id(sema.db) != file
        || !template.syntax().text_range().contains_range(mapped.range)
        || mapped.range.is_empty()
    {
        return None;
    }
    let source = template
        .syntax()
        .covering_element(mapped.range)
        .into_token()?;
    (source.text_range() == mapped.range && source.text() == token.text()).then_some(source)
}

pub fn field(
    sema: &Semantics<'_, RootDatabase>,
    file: FileId,
    definition: &ast::MacroRules,
    field: &ast::RecordExprField,
) -> Option<TemplateField> {
    use ast::HasGenericArgs;
    if Scope::Field.generated(field.syntax()) {
        return None;
    }
    let ast::Expr::PathExpr(value) = field.expr()? else {
        return None;
    };
    let path = value.path()?;
    let segment = path.segment()?;
    if segment.coloncolon_token().is_some() || segment.generic_arg_list().is_some() {
        return None;
    }
    let template = definition.token_tree()?;
    let source = |token| mapped(sema, file, &template, &token);
    let name = source(field.name_ref()?.syntax().first_token()?)?;
    let colon = source(field.colon_token()?)?;
    let binding = source(path.as_single_name_ref()?.syntax().first_token()?)?;
    if name.text_range().end() > colon.text_range().start()
        || colon.text_range().end() > binding.text_range().start()
    {
        return None;
    }
    Some(TemplateField {
        at: Span {
            start: name.text_range().start().into(),
            end: binding.text_range().end().into(),
        },
        name: name.text().to_owned(),
        binding: binding.text().to_owned(),
    })
}
