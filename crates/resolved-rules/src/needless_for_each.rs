use crate::iterator_map_site::bare;
use crate::SourceEdit;
use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, IteratorMap, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::needless_for_each",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    ask: Ask,
    message: &'static str,
    changes: Vec<Vec<SourceEdit>>,
    maybe_incorrect: bool,
}

impl Site {
    pub fn lower(call: &ast::MethodCallExpr) -> Option<Self> {
        if !call
            .name_ref()
            .is_some_and(|name| name.text() == "for_each")
        {
            return None;
        }
        let mut arguments = call.arg_list()?.args();
        let callback = arguments.next()?;
        if arguments.next().is_some() {
            return None;
        }
        let ast::Expr::ClosureExpr(closure) = bare(callback)? else {
            return None;
        };
        if closure.async_token().is_some() || closure.gen_token().is_some() {
            return None;
        }
        let mut params = closure.param_list()?.params();
        let parameter = params.next()?;
        if params.next().is_some() {
            return None;
        }
        let pattern = parameter.pat()?;
        let mut maybe_incorrect = parameter.ty().is_none();
        let pattern_text = pattern.syntax().text().to_string();
        let body = closure.body()?;
        if let ast::Expr::BlockExpr(block) = &body
            && block.unsafe_token().is_some()
        {
            return None;
        }
        let range = statement_or_tail(call)?;
        let receiver = bare(call.receiver()?)?;
        let ast::Expr::MethodCallExpr(iterator) = receiver else {
            return None;
        };
        if !matches!(
            iterator.name_ref()?.text(),
            "iter" | "iter_mut" | "into_iter" | "keys" | "values"
        ) || iterator.arg_list()?.args().next().is_some()
        {
            return None;
        }
        let source = iterator.syntax().text().to_string();
        let body_text = body.syntax().text().to_string();
        let loop_body = match body {
            ast::Expr::BlockExpr(block) => {
                let mut statements = block.statements();
                if matches!(statements.next(), Some(ast::Stmt::LetStmt(_)))
                    && statements.next().is_none()
                {
                    format!("{{ {body_text} }}")
                } else {
                    body_text
                }
            },
            ast::Expr::BinExpr(binary)
                if matches!(
                    binary.op_kind(),
                    Some(ast::BinaryOp::Assignment { op: None })
                ) && matches!(binary.lhs(), Some(ast::Expr::UnderscoreExpr(_))) =>
            {
                format!("{{ {body_text} }}")
            },
            _ => format!("{{ {body_text}; }}"),
        };
        let replacement = format!("for {pattern_text} in {source} {loop_body}");
        let mut changes = vec![vec![SourceEdit { range, replacement }]];
        let returns = closure_returns(&closure)?;
        if !returns.is_empty() {
            maybe_incorrect = true;
            changes.push(
                returns
                    .into_iter()
                    .map(|range| SourceEdit {
                        range,
                        replacement: "continue".to_owned(),
                    })
                    .collect(),
            );
        }
        let expression = call.syntax().text_range();
        Some(Self {
            range,
            ask: crate::ask(expression, Want::IteratorMap(IteratorMap::NeedlessForEach)),
            message: "needless use of `for_each`",
            changes,
            maybe_incorrect,
        })
    }

    pub fn candidate(&self, facts: &Facts) -> Option<Candidate> {
        if !matches!(
            facts.answer(self.ask.span, self.ask.want)?,
            Answer::Holds(true)
        ) {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: self.message,
        })
    }

    pub fn question(&self) -> Ask {
        self.ask
    }

    pub fn changes(&self) -> &[Vec<SourceEdit>] {
        &self.changes
    }

    pub fn maybe_incorrect(&self) -> bool {
        self.maybe_incorrect
    }
}

fn statement_or_tail(call: &ast::MethodCallExpr) -> Option<TextRange> {
    let Some(parent) = call.syntax().parent() else {
        return None;
    };
    if ast::ExprStmt::can_cast(parent.kind()) {
        let statement = ast::ExprStmt::cast(parent)?;
        return statement
            .expr()
            .is_some_and(|expression| {
                expression.syntax().text_range() == call.syntax().text_range()
            })
            .then_some(statement.syntax().text_range());
    }
    let block = ast::StmtList::cast(parent)?;
    block
        .tail_expr()
        .is_some_and(|expression| expression.syntax().text_range() == call.syntax().text_range())
        .then_some(call.syntax().text_range())
}

fn closure_returns(closure: &ast::ClosureExpr) -> Option<Vec<TextRange>> {
    let root = closure.body()?.syntax().clone();
    let mut returns = Vec::new();
    for node in root.descendants() {
        let Some(ret) = ast::ReturnExpr::cast(node.clone()) else {
            continue;
        };
        let mut parent = node.parent();
        let mut inside_loop = false;
        let mut nested_closure = false;
        while let Some(ancestor) = parent {
            if ast::ClosureExpr::can_cast(ancestor.kind()) {
                nested_closure = ancestor.text_range() != closure.syntax().text_range();
                break;
            }
            if ast::LoopExpr::can_cast(ancestor.kind())
                || ast::ForExpr::can_cast(ancestor.kind())
                || ast::WhileExpr::can_cast(ancestor.kind())
            {
                inside_loop = true;
            }
            parent = ancestor.parent();
        }
        if nested_closure {
            continue;
        }
        if inside_loop {
            return None;
        }
        returns.push(ret.syntax().text_range());
    }
    Some(returns)
}

#[cfg(test)]
#[path = "tests/needless_for_each.rs"]
mod tests;
