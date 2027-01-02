//! Rebuilding a local record from its own unchanged fields.
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::{HasAttrs, RangeItem}};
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

fn source_name(expr: &ast::Expr) -> Option<String> {
    let ast::Expr::PathExpr(path) = expr else {
        return None;
    };
    Some(path.path()?.as_single_name_ref()?.text().to_string())
}

impl Site {
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(record) = ast::RecordExpr::cast(node.clone()) {
            let list = record.record_expr_field_list()?;
            let mut source = list.spread().map(|expr| expr.syntax().text().to_string());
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
                let base = source_name(&projection.expr()?)?;
                if let Some(spread) = list.spread() {
                    if source_name(&spread)? != base {
                        return None;
                    }
                }
                if source.as_ref().is_some_and(|value| value != &base) {
                    return None;
                }
                source = Some(base);
            }
            return Some(Self {
                range: node.text_range(),
                replacement: source?,
            });
        }
        let range = ast::RangeExpr::cast(node.clone())?;
        if range.op_kind()? != ast::RangeOp::Exclusive {
            return None;
        }
        let ast::Expr::FieldExpr(start) = range.start()? else {
            return None;
        };
        let ast::Expr::FieldExpr(end) = range.end()? else {
            return None;
        };
        if start.name_ref()?.text() != "start" || end.name_ref()?.text() != "end" {
            return None;
        }
        let first = source_name(&start.expr()?)?;
        let second = source_name(&end.expr()?)?;
        (first == second).then_some(Self {
            range: node.text_range(),
            replacement: first,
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
