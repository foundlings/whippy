//! Rebuilding a local record from its own unchanged fields.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasAttrs, RangeItem},
};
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
            let mut source = match list.spread() {
                Some(ast::Expr::PrefixExpr(deref)) => {
                    if list.fields().next().is_some() || deref.op_kind()? != ast::UnaryOp::Deref {
                        return None;
                    }
                    match deref.expr()? {
                        ast::Expr::PathExpr(path)
                            if path.syntax().text().eq("self")
                                && record.path()?.syntax().text().eq("Self")
                                && !ast::RefExpr::can_cast(node.parent()?.kind()) =>
                        {
                            ()
                        },
                        ast::Expr::CallExpr(call)
                            if ast::RefExpr::cast(node.parent()?)?.mut_token().is_some()
                                && matches!(
                                    call.arg_list()?.args().next()?,
                                    ast::Expr::RecordExpr(_)
                                )
                                && call.arg_list()?.args().count() == 1 =>
                        {
                            ()
                        },
                        _ => return None,
                    }
                    Some(deref.syntax().text().to_string())
                },
                Some(expr) => Some(source_name(&expr)?),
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
                let base = source_name(&projection.expr()?)?;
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
