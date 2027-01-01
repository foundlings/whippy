use ra_ap_syntax::{AstNode, SyntaxKind, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::mixed_read_write_in_expression",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    write: TextRange,
    name: String,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Vec<Self> {
        let Some(write) = ast::BinExpr::cast(node.clone()) else {
            return Vec::new();
        };
        if !matches!(write.op_kind(), Some(ast::BinaryOp::Assignment { .. })) {
            return Vec::new();
        }
        let Some(lhs) = write.lhs() else {
            return Vec::new();
        };
        let Some(name) = direct_name(&lhs) else {
            return Vec::new();
        };
        if !write
            .syntax()
            .ancestors()
            .any(|ancestor| ast::BlockExpr::can_cast(ancestor.kind()))
        {
            return Vec::new();
        }

        let write_range = lhs.syntax().text_range();
        let mut branch = write.syntax().clone();
        let mut sites = Vec::new();
        while let Some(parent) = branch.parent() {
            if is_short_circuit(&parent) || ast::ClosureExpr::can_cast(parent.kind()) {
                break;
            }
            if is_unsequenced_parent(&parent) {
                for sibling in parent
                    .children()
                    .filter(|child| !child.text_range().contains_range(branch.text_range()))
                {
                    collect_reads(&sibling, write_range, &name, &mut sites);
                }
            }
            if ast::Fn::can_cast(parent.kind()) || ast::SourceFile::can_cast(parent.kind()) {
                break;
            }
            branch = parent;
        }
        sites.sort_by_key(|site| (site.range.start(), site.range.end()));
        sites.dedup_by_key(|site| site.range);
        sites
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.range, Want::SameLocal(crate::span(self.write)))
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, String)> {
        (facts.answer(self.ask().span, self.ask().want) == Some(&Answer::Holds(true))).then(|| {
            (
                Candidate {
                    lint: &LINT,
                    range: self.range,
                    message: "read and write of the same local have unsequenced evaluation order",
                },
                format!("unsequenced read of `{}`", self.name),
            )
        })
    }
}

fn direct_name(expression: &ast::Expr) -> Option<String> {
    let ast::Expr::PathExpr(path) = expression else {
        return None;
    };
    let path = path.path()?;
    if path.qualifier().is_some() {
        return None;
    }
    Some(path.segment()?.name_ref()?.text().to_string())
}

fn is_unsequenced_parent(node: &SyntaxNode) -> bool {
    matches!(
        node.kind(),
        SyntaxKind::BIN_EXPR
            | SyntaxKind::CALL_EXPR
            | SyntaxKind::METHOD_CALL_EXPR
            | SyntaxKind::ARG_LIST
            | SyntaxKind::TUPLE_EXPR
            | SyntaxKind::ARRAY_EXPR
            | SyntaxKind::RECORD_EXPR
            | SyntaxKind::RECORD_EXPR_FIELD_LIST
            | SyntaxKind::INDEX_EXPR
    )
}

fn is_short_circuit(node: &SyntaxNode) -> bool {
    ast::BinExpr::cast(node.clone()).is_some_and(|binary| {
        matches!(
            binary.op_kind(),
            Some(ast::BinaryOp::LogicOp(ast::LogicOp::And | ast::LogicOp::Or))
        )
    })
}

fn collect_reads(node: &SyntaxNode, write: TextRange, name: &str, sites: &mut Vec<Site>) {
    let mut pending = vec![node.clone()];
    while let Some(current) = pending.pop() {
        if ast::ClosureExpr::can_cast(current.kind())
            || ast::RefExpr::can_cast(current.kind())
            || ast::Fn::can_cast(current.kind())
        {
            continue;
        }
        if let Some(ast::Expr::PathExpr(path)) = ast::Expr::cast(current.clone()) {
            if direct_name(&ast::Expr::PathExpr(path)).as_deref() == Some(name)
                && !is_assignment_target(&current)
            {
                sites.push(Site {
                    range: current.text_range(),
                    write,
                    name: name.to_owned(),
                });
            }
            continue;
        }
        pending.extend(current.children());
    }
}

fn is_assignment_target(node: &SyntaxNode) -> bool {
    node.parent()
        .and_then(ast::BinExpr::cast)
        .is_some_and(|parent| {
            matches!(
                parent.op_kind(),
                Some(ast::BinaryOp::Assignment { op: None })
            ) && parent.lhs().is_some_and(|lhs| lhs.syntax() == node)
        })
}

#[cfg(test)]
#[path = "tests/mixed_read_write_in_expression.rs"]
mod tests;
