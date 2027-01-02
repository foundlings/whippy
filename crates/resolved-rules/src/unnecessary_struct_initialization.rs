//! Rebuilding a local record from its own unchanged fields.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasAttrs};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::unnecessary_struct_initialization",
    groups: &["clippy::nursery"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    replacement: String,
}

fn binding(expr: ast::Expr) -> Option<String> {
    let ast::Expr::PathExpr(path) = expr else {
        return None;
    };
    Some(path.path()?.as_single_name_ref()?.text().to_string())
}

impl Site {
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::RecordExpr::can_cast(node.kind()) {
            return None;
        }
        let list = ast::RecordExpr::cast(node.clone())?.record_expr_field_list()?;
        let mut source = match list.spread() {
            Some(expr) => Some(binding(expr)?),
            None => None,
        };
        for field in list.fields() {
            if field.attrs().next().is_some() {
                return None;
            }
            let ast::Expr::FieldExpr(projection) = field.expr()? else {
                return None;
            };
            if projection.name_ref()?.text() != field.name_ref()?.text() {
                return None;
            }
            let base = binding(projection.expr()?)?;
            if source.as_ref().is_some_and(|s| s != &base) {
                return None;
            }
            source = Some(base);
        }
        Some(Self {
            range: node.text_range(),
            replacement: source?,
        })
    }

    pub fn questions(&self) -> [Ask; 1] {
        [crate::ask(self.range, Want::SameRecordSource)]
    }

    pub fn check(&self, facts: &Facts) -> Option<(Candidate, crate::SourceEdit)> {
        let [ask] = self.questions();
        facts.holds(ask.span, ask.want).then(|| {
            (
                Candidate {
                    lint: &LINT,
                    range: self.range,
                    message: "unnecessary struct building",
                },
                crate::SourceEdit {
                    range: self.range,
                    replacement: self.replacement.clone(),
                },
            )
        })
    }
}

#[cfg(test)]
#[path = "tests/unnecessary_struct_initialization.rs"]
mod tests;
