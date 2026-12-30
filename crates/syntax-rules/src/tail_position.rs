use ra_ap_syntax::{AstNode, SyntaxNode, ast, ast::HasLoopBody, match_ast};

#[derive(Clone, Copy)]
pub(crate) enum Position {
    /// A value that becomes the output of a function, closure, or async block.
    Value,
    /// A control transfer also ends a block when it is the final statement.
    Transfer,
    /// A transfer replaced by `()` must still agree with neighboring match arms.
    UnitTransfer,
}

pub(crate) enum Boundary {
    Return,
    Loop(LoopBoundary),
}

pub(crate) struct LoopBoundary {
    pub(crate) label: Option<ast::Label>,
}

pub(crate) fn unparenthesized(mut expression: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(group) = expression {
        expression = group.expr()?;
    }
    Some(expression)
}

pub(crate) fn outer_parentheses(node: &SyntaxNode) -> SyntaxNode {
    node.ancestors()
        .take_while(|ancestor| ancestor == node || ast::ParenExpr::can_cast(ancestor.kind()))
        .last()
        .unwrap_or_else(|| node.clone())
}

pub(crate) fn lexical_block(block: &ast::BlockExpr) -> bool {
    block.modifier().is_none() || block.unsafe_token().is_some()
}

fn branch_of(branch: &SyntaxNode, condition: &ast::IfExpr) -> bool {
    condition
        .then_branch()
        .is_some_and(|block| block.syntax() == branch)
        || condition
            .else_branch()
            .is_some_and(|other| other.syntax() == branch)
}

pub(crate) fn loop_body(owner: &SyntaxNode, block: &SyntaxNode) -> Option<LoopBoundary> {
    let same = |body: Option<ast::BlockExpr>| body.is_some_and(|body| body.syntax() == block);
    match_ast!(match owner {
        ast::LoopExpr(loop_expr) => same(loop_expr.loop_body()).then(|| LoopBoundary {
            label: loop_expr.label()
        }),
        ast::WhileExpr(loop_expr) => same(loop_expr.loop_body()).then(|| LoopBoundary {
            label: loop_expr.label()
        }),
        ast::ForExpr(loop_expr) => same(loop_expr.loop_body()).then(|| LoopBoundary {
            label: loop_expr.label()
        }),
        _ => None,
    })
}

fn obvious_unit(expression: ast::Expr) -> bool {
    match unparenthesized(expression) {
        Some(ast::Expr::BlockExpr(block)) if lexical_block(&block) => block
            .stmt_list()
            .is_some_and(|list| list.tail_expr().is_none_or(obvious_unit)),
        Some(ast::Expr::TupleExpr(tuple)) => tuple.fields().next().is_none(),
        Some(ast::Expr::ReturnExpr(_) | ast::Expr::ContinueExpr(_) | ast::Expr::BreakExpr(_)) => {
            true
        },
        _ => false,
    }
}

pub(crate) fn boundary(start: &SyntaxNode, position: Position) -> Option<Boundary> {
    let mut current = start.clone();
    let transfer = matches!(position, Position::Transfer | Position::UnitTransfer);
    loop {
        let parent = current.parent()?;
        match_ast!(match parent {
            ast::Fn(function) =>
                return function
                    .body()
                    .filter(|body| body.syntax() == &current)
                    .map(|_| Boundary::Return),
            ast::ClosureExpr(closure) =>
                return closure
                    .body()
                    .filter(|body| body.syntax() == &current)
                    .map(|_| Boundary::Return),
            ast::ParenExpr(_) => current = parent,
            ast::IfExpr(condition) if transfer && branch_of(&current, &condition) =>
                current = parent,
            ast::MatchArm(arm)
                if transfer && arm.expr().is_some_and(|result| result.syntax() == &current) =>
            {
                let arms = ast::MatchArmList::cast(arm.syntax().parent()?)?;
                if matches!(position, Position::UnitTransfer)
                    && arms
                        .arms()
                        .any(|other| other != arm && !other.expr().is_some_and(obvious_unit))
                {
                    return None;
                }
                current = ast::MatchExpr::cast(arms.syntax().parent()?)?
                    .syntax()
                    .clone();
            },
            ast::StmtList(list) => {
                let tail = list.tail_expr();
                let is_tail = tail.as_ref().is_some_and(|tail| tail.syntax() == &current);
                let final_statement = transfer
                    && ast::ExprStmt::can_cast(current.kind())
                    && tail.is_none()
                    && list
                        .statements()
                        .last()
                        .is_some_and(|stmt| stmt.syntax() == &current);
                if !is_tail && !final_statement {
                    return None;
                }
                let block = ast::BlockExpr::cast(parent.parent()?)?;
                if block.async_token().is_some() && block.gen_token().is_none() {
                    return Some(Boundary::Return);
                }
                if !lexical_block(&block) {
                    return None;
                }
                let owner = block.syntax().parent()?;
                if let Some(boundary) = loop_body(&owner, block.syntax()) {
                    return Some(Boundary::Loop(boundary));
                }
                current = block.syntax().clone();
            },
            ast::ExprStmt(_) if transfer => current = parent,
            _ => return None,
        });
    }
}
