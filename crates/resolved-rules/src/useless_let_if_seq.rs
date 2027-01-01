//! A scalar binding followed immediately by assignments in an `if`.
use ra_ap_syntax::ast::HasName;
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
    pub declaration: TextRange,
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
        if binding.at_token().is_some() || binding.ref_token().is_some() {
            return None;
        }
        let next = node.next_sibling()?;
        let branch = if let Some(stmt) = ast::ExprStmt::cast(next.clone()) {
            if stmt.semicolon_token().is_some() {
                return None;
            }
            ast::IfExpr::cast(stmt.expr()?.syntax().clone())?
        } else {
            ast::IfExpr::cast(next)?
        };
        let end = branch.syntax().text_range().end();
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
        // Only the two possible assignment targets may mention this binding.
        // Count macro argument tokens too, conservatively skipping shadows.
        let mentions = branch
            .syntax()
            .descendants_with_tokens()
            .filter_map(|n| n.into_token())
            .filter(|token| {
                token.kind() == ra_ap_syntax::SyntaxKind::IDENT && token.text() == name.as_str()
            })
            .count();
        if mentions != 1 + usize::from(else_assignment.is_some()) {
            return None;
        }
        let value = then_assignment.value.syntax().text_range();
        let initial = local.initializer();
        let fallback = else_assignment
            .as_ref()
            .map(|assignment| assignment.value.syntax().text().to_string())
            .or_else(|| {
                initial
                    .as_ref()
                    .map(|expression| expression.syntax().text().to_string())
            })?;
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
        let mutability = binding.mut_token().map_or("", |_| "<mut> ");
        let replacement = format!(
            "let {mutability}{name} = if {condition} {{ {then_prefix}{} }} else {{ {else_prefix}{fallback} }};",
            then_assignment.value.syntax().text(),
        );
        let declaration = local.let_token()?.text_range();
        Some(Self {
            declaration,
            range: TextRange::new(declaration.start(), end),
            value,
            edit: SourceEdit {
                range: TextRange::new(declaration.start(), end),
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
        matches!(
            facts.type_of(self.ask().span),
            Some(Type::Integer(_) | Type::Float(_))
        )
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
    if list.tail_expr().is_some() {
        return None;
    }
    let final_statement = list.statements().last()?;
    let expression = ast::ExprStmt::cast(final_statement.syntax().clone())?;
    expression.semicolon_token()?;
    let assignment = ast::BinExpr::cast(expression.expr()?.syntax().clone())?;
    if assignment.op_kind()? != (ast::BinaryOp::Assignment { op: None })
        || assignment.lhs()?.syntax().text() != name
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
    if has_prefix {
        "..; ".to_owned()
    } else {
        String::new()
    }
}

#[cfg(test)]
#[path = "tests/useless_let_if_seq.rs"]
mod tests;
