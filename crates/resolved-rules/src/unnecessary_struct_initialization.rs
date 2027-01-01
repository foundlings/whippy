//! Detect record literals that reconstruct one local record without changing it.
use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasAttrs};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_struct_initialization",
    groups: &["clippy::nursery", "clippy::all"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    source: TextRange,
    edit: TextRange,
    replacement: String,
    mutability: bool,
}

impl Site {
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let record = ast::RecordExpr::cast(node.clone())?;
        let list = record.record_expr_field_list()?;
        if record.syntax().ancestors().any(|ancestor| ast::MacroCall::can_cast(ancestor.kind()))
            || list.fields().any(|field| field.attrs().next().is_some())
        { return None; }
        let base = list.spread();
        let (source, edit, replacement) = if let Some(base) = base {
            if list.fields().next().is_some() { return None; }
            let expr = base.syntax();
            let ast::Expr::PathExpr(path) = ast::Expr::cast(expr.clone())? else { return None; };
            let name = path.path()?.as_single_name_ref()?.text().to_string();
            (expr.text_range(), expr.text_range(), name)
        } else {
            let mut source_name: Option<String> = None;
            for field in list.fields() {
                let name = field.name_ref()?.text().to_string();
                let ast::Expr::FieldExpr(projection) = field.expr()? else { return None; };
                if projection.field()?.as_name_ref()?.text() != name { return None; }
                let ast::Expr::PathExpr(path) = projection.expr()? else { return None; };
                let binding = path.path()?.as_single_name_ref()?.text().to_string();
                if source_name.as_ref().is_some_and(|previous| previous != &binding) { return None; }
                source_name = Some(binding);
            }
            let source = source_name?;
            (node.text_range(), node.text_range(), source)
        };
        let mutable = record.syntax().text().to_string().contains("&mut");
        Some(Self { range: node.text_range(), source, edit, replacement, mutability: mutable })
    }

    pub fn questions(&self) -> [Ask; 3] {
        [
            ask(self.range, Want::SameRecordSource),
            ask(self.range, Want::RecordSourceCopy),
            ask(self.range, if self.mutability { Want::MutableBinding } else { Want::SameRecordSource }),
        ]
    }

    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        if !facts.holds(self.questions()[0].span, Want::SameRecordSource)
            || facts.holds(self.questions()[1].span, Want::RecordSourceCopy)
            || (self.mutability && !facts.holds(self.questions()[2].span, Want::MutableBinding))
        { return None; }
        Some((Candidate { lint: &LINT, range: self.range, message: "unnecessary struct building" }, crate::SourceEdit { range: self.edit, replacement: self.replacement.clone() }))
    }
}

fn ask(range: TextRange, want: Want) -> Ask {
    Ask { span: Span { start: range.start().into(), end: range.end().into() }, want }
}
