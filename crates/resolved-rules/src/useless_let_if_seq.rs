//! A scalar binding followed immediately by assignments in an `if`.
use crate::SourceEdit;
use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Type, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::useless_let_if_seq",
    groups: &["clippy::nursery"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    value: TextRange,
    pub edit: SourceEdit,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let local = ast::LetStmt::cast(node.clone())?;
        let ast::Pat::IdentPat(binding) = local.pat()? else {
            return None;
        };
        let name = binding.name()?.text().to_string();
        ast::StmtList::cast(node.parent()?)?;
        let next = node.next_sibling();
        let (branch, end) = match next {
            Some(next) if ast::ExprStmt::can_cast(next.kind()) => {
                let statement = ast::ExprStmt::cast(next)?;
                let branch = ast::IfExpr::cast(statement.expr()?.syntax().clone())?;
                let end = statement.syntax().text_range().end();
                (branch, end)
            },
            Some(next) => {
                let ast::Expr::IfExpr(branch) = ast::Expr::cast(next)? else {
                    return None;
                };
                let end = branch.syntax().text_range().end();
                (branch, end)
            },
            None => {
                let list = ast::StmtList::cast(node.parent()?)?;
                let ast::Expr::IfExpr(branch) = list.tail_expr()? else {
                    return None;
                };
                let end = branch.syntax().text_range().end();
                (branch, end)
            },
        };
        let then_branch = branch.then_branch()?;
        let then_assignment = final_assignment(&then_branch, &name)?;
        let else_assignment = match branch.else_branch() {
            Some(ast::ElseBranch::Block(other)) => final_assignment(&other, &name),
            Some(ast::ElseBranch::IfExpr(_)) => return None,
            None => None,
        };
        if else_assignment.is_none() && local.initializer().is_none() {
            return None;
        }
        if references_name(branch.condition()?.syntax(), &name)
            || references_name(then_branch.syntax(), &name)
            || branch.else_branch().is_some_and(|other| match other {
                ast::ElseBranch::Block(block) => references_name(block.syntax(), &name),
                ast::ElseBranch::IfExpr(_) => true,
            })
        {
            return None;
        }
        if shadows_name(then_branch.syntax(), &name)
            || branch.else_branch().is_some_and(|other| match other {
                ast::ElseBranch::Block(block) => shadows_name(block.syntax(), &name),
                ast::ElseBranch::IfExpr(_) => true,
            })
        {
            return None;
        }
        let value = then_assignment.value.syntax().text_range();
        let initial = local.initializer();
        let fallback = else_assignment
            .as_ref()
            .map(|assignment| assignment.value.syntax().text().to_string())
            .or_else(|| initial.as_ref().map(|expression| expression.syntax().text().to_string()))?;
        let then_prefix = prefix(&then_branch, &then_assignment.statement);
        let else_prefix = branch
            .else_branch()
            .and_then(|other| match other {
                ast::ElseBranch::Block(block) => Some(prefix(
                    &block,
                    else_assignment
                        .as_ref()
                        .map_or_else(|| block.syntax(), |assignment| &assignment.statement),
                )),
                ast::ElseBranch::IfExpr(_) => None,
            })
            .unwrap_or_default();
        let condition = branch.condition()?.syntax().text().to_string();
        let mutability = binding.mut_token().map_or("", |_| "mut ");
        let replacement = format!(
            "let {mutability}{name} = if {condition} {{{then_prefix}{}}} else {{{else_prefix}{fallback}}};",
            then_assignment.value.syntax().text(),
        );
        Some(Self {
            range: TextRange::new(local.syntax().text_range().start(), end),
            value,
            edit: SourceEdit {
                range: TextRange::new(local.syntax().text_range().start(), end),
                replacement,
            },
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        crate::ask(self.value, Want::Type)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        matches!(facts.type_of(self.ask().span), Some(Type::Integer(_) | Type::Float(_)))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "`if _ { .. } else { .. }` is an expression",
            })
    }
}

struct Assignment {
    statement: SyntaxNode,
    value: ast::Expr,
}

fn final_assignment(block: &ast::BlockExpr, name: &str) -> Option<Assignment> {
    let list = block.stmt_list()?;
    let statements = list.statements().collect::<Vec<_>>();
    let final_statement = statements.last()?;
    let expression = ast::ExprStmt::cast(final_statement.syntax().clone())?;
    let assignment = ast::BinExpr::cast(expression.expr()?.syntax().clone())?;
    if assignment.op_kind()? != (ast::BinaryOp::Assignment { op: None })
        || !is_name(assignment.lhs()?.syntax(), name)
        || statements
            .iter()
            .take(statements.len().saturating_sub(1))
            .any(|statement| references_name(statement.syntax(), name))
    {
        return None;
    }
    Some(Assignment {
        statement: final_statement.syntax().clone(),
        value: assignment.rhs()?,
    })
}

fn prefix(block: &ast::BlockExpr, final_statement: &SyntaxNode) -> String {
    let has_prefix = block
        .stmt_list()
        .into_iter()
        .flat_map(|list| list.statements())
        .take_while(|statement| statement.syntax() != final_statement)
        .next()
        .is_some();
    if has_prefix { "..; ".to_owned() } else { String::new() }
}

fn is_name(node: &SyntaxNode, name: &str) -> bool {
    ast::PathExpr::cast(node.clone())
        .and_then(|path| path.path())
        .and_then(|path| path.segment())
        .and_then(|segment| segment.name_ref())
        .is_some_and(|reference| reference.text() == name)
}

fn references_name(node: &SyntaxNode, name: &str) -> bool {
    node.descendants().filter_map(ast::NameRef::cast).any(|reference| {
        reference.text() == name
            && !reference
                .syntax()
                .ancestors()
                .take_while(|ancestor| ancestor != node)
                .any(|ancestor| ast::BinExpr::cast(ancestor.clone()).is_some_and(|assignment| {
                    assignment.op_kind() == Some(ast::BinaryOp::Assignment { op: None })
                        && assignment.lhs().is_some_and(|lhs| {
                            lhs.syntax().descendants().any(|descendant| descendant == *reference.syntax())
                        })
                }))
    })
}

fn shadows_name(node: &SyntaxNode, name: &str) -> bool {
    node.descendants().filter_map(ast::LetStmt::cast).any(|local| {
        local.pat().is_some_and(|pattern| {
            ast::IdentPat::cast(pattern.syntax().clone())
                .and_then(|binding| binding.name())
                .is_some_and(|binding| binding.text() == name)
        })
    })
}

#[cfg(test)]
#[path = "tests/useless_let_if_seq.rs"]
mod tests;
