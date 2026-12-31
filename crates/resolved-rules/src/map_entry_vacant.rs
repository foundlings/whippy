//! Follow conditional paths to decide whether every exit supplies a value.
use super::{Edit, identifier};
use ra_ap_syntax::{
    AstNode, TextRange, ast,
    ast::{HasArgList, HasName},
};

struct Insertion {
    call: ast::MethodCallExpr,
    value: ast::Expr,
}

struct Search<'a> {
    map: &'a str,
    key: &'a str,
    calls: Vec<Insertion>,
    semis: Vec<TextRange>,
}

#[derive(PartialEq, Eq)]
enum Exit {
    Value,
    Other,
}

impl Search<'_> {
    fn block(&mut self, block: &ast::BlockExpr) -> Option<Exit> {
        let list = block.stmt_list()?;
        let mut exit = Exit::Other;
        let start = self.calls.len();
        for statement in list.statements() {
            let before = self.calls.len();
            exit = match statement {
                ast::Stmt::ExprStmt(stmt) => {
                    let exit = self.expr(stmt.expr()?)?;
                    if exit == Exit::Value
                        && let Some(token) = stmt.semicolon_token()
                    {
                        self.semis.push(token.text_range());
                    }
                    exit
                },
                ast::Stmt::Item(_) | ast::Stmt::LetStmt(_) => Exit::Other,
            };
            if before != start && self.calls.len() != before {
                return None;
            }
        }
        if let Some(tail) = list.tail_expr() {
            let before = self.calls.len();
            exit = self.expr(tail)?;
            if before != start && self.calls.len() != before {
                return None;
            }
        }
        Some(exit)
    }

    fn expr(&mut self, expr: ast::Expr) -> Option<Exit> {
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Unrecognized expressions prevent a value-only entry rewrite"
        )]
        match expr {
            ast::Expr::BlockExpr(block) => self.block(&block),
            ast::Expr::IfExpr(branch) => {
                let left = self.block(&branch.then_branch()?)?;
                let right = match branch.else_branch() {
                    Some(ast::ElseBranch::Block(block)) => self.block(&block)?,
                    Some(ast::ElseBranch::IfExpr(next)) => self.expr(ast::Expr::IfExpr(next))?,
                    None => Exit::Other,
                };
                Some(if left == Exit::Value && right == Exit::Value {
                    Exit::Value
                } else {
                    Exit::Other
                })
            },
            ast::Expr::MatchExpr(branch) => {
                let mut exit = Exit::Value;
                for arm in branch.match_arm_list()?.arms() {
                    if self.expr(arm.expr()?)? == Exit::Other {
                        exit = Exit::Other;
                    }
                }
                Some(exit)
            },
            ast::Expr::MethodCallExpr(call)
                if call.name_ref()?.text() == "insert"
                    && identifier(&call.receiver()?).as_deref() == Some(self.map) =>
            {
                let mut args = call.arg_list()?.args();
                if args.next()?.syntax().text() != self.key {
                    return None;
                }
                let value = args.next()?;
                if args.next().is_some() {
                    return None;
                }
                self.calls.push(Insertion { call, value });
                Some(Exit::Value)
            },
            _ => Some(Exit::Other),
        }
    }
}

pub(super) fn lower(map: &str, key: &str, block: &ast::BlockExpr) -> Option<Edit> {
    let mut search = Search {
        map,
        key,
        calls: Vec::new(),
        semis: Vec::new(),
    };
    let mut exit = search.block(block)?;
    let mut uses = 0usize;
    let mut keys = 0usize;
    let mut captures_entry = false;
    for node in block.syntax().descendants() {
        if ast::MacroCall::can_cast(node.kind())
            || ast::Item::can_cast(node.kind())
            || ast::AwaitExpr::can_cast(node.kind())
            || ast::ClosureExpr::can_cast(node.kind())
        {
            return None;
        }
        if ast::ReturnExpr::can_cast(node.kind())
            || ast::TryExpr::can_cast(node.kind())
            || ast::BreakExpr::can_cast(node.kind())
            || ast::ContinueExpr::can_cast(node.kind())
        {
            exit = Exit::Other;
        }
        if let Some(binding) = ast::IdentPat::cast(node.clone()) {
            let name = binding.name()?;
            if name.text() == map || name.text() == key {
                return None;
            }
        }
        if let Some(path) = ast::PathExpr::cast(node) {
            let text = path.syntax().text();
            uses = uses.checked_add(usize::from(text == map))?;
            keys = keys.checked_add(usize::from(text == key))?;
            captures_entry |= text == "e";
        }
    }
    // All references must belong to the recognized calls. This also rejects
    // accesses in guards, loops, value arguments and unvisited nested bodies.
    if uses == 0 || uses != search.calls.len() || (keys != 0 && keys != uses) {
        return None;
    }
    let lookup = format!("{map}.entry({key})");
    let list = block.stmt_list()?;
    if exit == Exit::Value
        && let [call] = search.calls.as_slice()
        && list.statements().count() == 1
        && list.tail_expr().is_none()
        && let Some(ast::Stmt::ExprStmt(stmt)) = list.statements().next()
        && stmt.expr()?.syntax().text_range() == call.call.syntax().text_range()
    {
        let value = call.value.syntax().text();
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Other inserted expressions stay inside the lazy closure"
        )]
        return Some(Edit::Value(match call.value {
            ast::Expr::PathExpr(_) | ast::Expr::Literal(_) => {
                format!("{lookup}.or_insert({value});")
            },
            _ => format!("{lookup}.or_insert_with(|| {value});"),
        }));
    }
    let mut edits = Vec::new();
    if exit == Exit::Value {
        edits.extend(search.semis.into_iter().map(|range| (range, String::new())));
    } else if captures_entry {
        return None;
    }
    for Insertion { call, value } in search.calls {
        let value = value.syntax().text();
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only statements, statement lists and match arms preserve the insertion result here"
        )]
        let replacement = match exit {
            Exit::Value => value.to_string(),
            // A vacant entry yields a mutable reference. The original
            // insertion returned None, which sibling arms may require.
            Exit::Other => match call.syntax().parent()?.kind() {
                ra_ap_syntax::SyntaxKind::EXPR_STMT => format!("e.insert({value})"),
                ra_ap_syntax::SyntaxKind::STMT_LIST => {
                    format!("e.insert({value});\n{}None", super::indent(call.syntax()))
                },
                ra_ap_syntax::SyntaxKind::MATCH_ARM => format!("{{ e.insert({value}); None }}"),
                _ => return None,
            },
        };
        edits.push((call.syntax().text_range(), replacement));
    }
    edits.sort_by_key(|(range, _)| range.start());
    let mut body = block.syntax().text().to_string();
    for (range, text) in edits.into_iter().rev() {
        let relative = range.checked_sub(block.syntax().text_range().start())?;
        body.replace_range(
            usize::from(relative.start())..usize::from(relative.end()),
            &text,
        );
    }
    Some(match exit {
        Exit::Value => Edit::Value(format!("{lookup}.or_insert_with(|| {body});")),
        Exit::Other => Edit::Vacant(format!("{lookup} {body}")),
    })
}
