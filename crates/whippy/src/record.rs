//! Direct record expressions with no update base.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_evidence::{Ask, Span, Want};

pub struct Record {
    name: String,
    fields: Vec<String>,
    pub range: TextRange,
}

impl Record {
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let expr = ast::RecordExpr::cast(node.clone())?;
        let fields = expr.record_expr_field_list()?;
        if fields.dotdot_token().is_some()
            || fields.fields().any(|field| {
                field
                    .syntax()
                    .children()
                    .any(|child| ast::Attr::can_cast(child.kind()))
            })
        {
            return None;
        }
        Some(Self {
            name: expr.path()?.segment()?.name_ref()?.text().to_string(),
            fields: fields
                .fields()
                .filter_map(|field| field.name_ref())
                .map(|name| name.text().to_string())
                .collect(),
            range: node.text_range(),
        })
    }

    pub fn affected(
        &self,
        changes: &crate::held_types::Changes<'_>,
        renames: &[(String, String)],
    ) -> bool {
        let incomplete = |name: &str| {
            changes.fields.get(name).is_some_and(|fields| {
                fields
                    .iter()
                    .any(|field| !self.fields.iter().any(|given| given == field))
            })
        };
        incomplete(&self.name)
            || renames
                .iter()
                .any(|(from, to)| to == &self.name && incomplete(from))
    }

    pub fn ask(&self) -> Ask {
        Ask {
            span: Span {
                start: self.range.start().into(),
                end: self.range.end().into(),
            },
            want: Want::MissingFields,
        }
    }
}
