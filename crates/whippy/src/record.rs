//! Direct record expressions with no update base.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_evidence::{Ask, Span, Want};

pub struct Record {
    pub name: String,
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
            range: node.text_range(),
        })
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
