use crate::{ask, code_range, container_type};
use ra_ap_syntax::{AstNode, TextRange, ast, ast::HasArgList};
use whippy_candidate::Candidate;
use whippy_evidence::{Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::map_entry",
    groups: &["clippy::perf", "clippy::default", "clippy::all"],
    default: whippy_levels::Level::Warn,
};

#[path = "map_entry_vacant.rs"]
mod vacant;

enum Edit {
    Branches(String),
    Value(String),
    Vacant(String),
    DiagnosticOnly,
}

pub struct Site {
    pub range: TextRange,
    receiver: TextRange,
    edit: Edit,
}

impl Site {
    #[must_use]
    pub fn lower(branch: &ast::IfExpr) -> Option<Self> {
        let (condition, hit) = match branch.condition()? {
            ast::Expr::PrefixExpr(prefix) if prefix.op_token()?.text() == "!" => {
                (prefix.expr()?, Entry::Vacant)
            },
            condition if branch.else_branch().is_some() => (condition, Entry::Occupied),
            _ => return None,
        };
        let ast::Expr::MethodCallExpr(contains) = condition else {
            return None;
        };
        if contains.name_ref()?.text() != "contains_key" {
            return None;
        }
        let receiver = contains.receiver()?;
        let lookup_key = contains.arg_list()?.args().next()?;
        let block = branch.then_branch()?;
        if let Some(other) = branch.else_branch() {
            let ast::ElseBranch::Block(other) = other else {
                return None;
            };
            let ast::Expr::RefExpr(reference) = lookup_key else {
                return None;
            };
            let map = identifier(&receiver)?;
            let key = identifier(&reference.expr()?)?;
            let first = Arm::parse(block, hit, &map, &key)?;
            let second = Arm::parse(other, hit.reverse(), &map, &key)?;
            let replacement = render(&map, &key, first, second, &indent(branch.syntax()))?;
            return Some(Self {
                range: code_range(branch.syntax()),
                receiver: receiver.syntax().text_range(),
                edit: Edit::Branches(replacement),
            });
        }
        if let Some(map) = identifier(&receiver)
            && let ast::Expr::RefExpr(reference) = &lookup_key
            && let Some(key) = reference.expr()
            && (identifier(&key).is_some() || matches!(key, ast::Expr::Literal(_)))
            && !block
                .syntax()
                .descendants()
                .any(|node| ast::MacroCall::can_cast(node.kind()))
        {
            return Some(Self {
                range: code_range(branch.syntax()),
                receiver: receiver.syntax().text_range(),
                edit: vacant::lower(&map, &key.syntax().text().to_string(), &block)?,
            });
        }
        let statements = block.stmt_list()?.statements().collect::<Vec<_>>();
        let [statement] = statements.as_slice() else {
            return None;
        };
        let ast::Stmt::ExprStmt(statement) = statement else {
            return None;
        };
        let ast::Expr::MethodCallExpr(insert) = statement.expr()? else {
            return None;
        };
        if insert.name_ref()?.text() != "insert"
            || insert.receiver()?.syntax().text() != receiver.syntax().text()
        {
            return None;
        }
        let mut arguments = insert.arg_list()?.args();
        let inserted_key = arguments.next()?;
        if arguments.next().is_none()
            || arguments.next().is_some()
            || key_text(&lookup_key) != key_text(&inserted_key)
        {
            return None;
        }
        Some(Self {
            range: code_range(branch.syntax()),
            receiver: receiver.syntax().text_range(),
            edit: Edit::DiagnosticOnly,
        })
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        ask(self.receiver, Want::Type)
    }

    #[must_use]
    fn is_tree(&self, facts: &Facts) -> bool {
        container_type::is_builtin(
            facts.answer(self.ask().span, Want::Type),
            &["collections::btree::map::BTreeMap"],
        )
    }

    #[must_use]
    pub fn replacement(&self, facts: &Facts) -> Option<std::borrow::Cow<'_, str>> {
        match &self.edit {
            Edit::Branches(text) | Edit::Value(text) => Some(text.as_str().into()),
            Edit::Vacant(body) => {
                let module = if self.is_tree(facts) {
                    "btree_map"
                } else {
                    "hash_map"
                };
                Some(format!("if let std::collections::{module}::Entry::Vacant(e) = {body}").into())
            },
            Edit::DiagnosticOnly => None,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ty = facts.answer(self.ask().span, Want::Type);
        if matches!(self.edit, Edit::Branches(_))
            && !container_type::is_builtin(ty, &["collections::hash::map::HashMap"])
        {
            return None;
        }
        container_type::is_map(ty).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: if self.is_tree(facts) {
                "usage of `contains_key` followed by `insert` on a `BTreeMap`"
            } else {
                "usage of `contains_key` followed by `insert` on a `HashMap`"
            },
        })
    }
}

fn key_text(expression: &ast::Expr) -> String {
    let text = expression.syntax().text().to_string();
    let trimmed = text.trim();
    trimmed
        .strip_prefix('&')
        .unwrap_or(trimmed)
        .trim()
        .to_owned()
}

#[cfg(test)]
#[path = "tests/map_entry.rs"]
mod tests;

#[derive(Clone, Copy)]
enum Entry {
    Occupied,
    Vacant,
}

impl Entry {
    fn reverse(self) -> Self {
        match self {
            Self::Occupied => Self::Vacant,
            Self::Vacant => Self::Occupied,
        }
    }

    fn pattern(self) -> &'static str {
        match self {
            Self::Occupied => "std::collections::hash_map::Entry::Occupied(mut e)",
            Self::Vacant => "std::collections::hash_map::Entry::Vacant(e)",
        }
    }
}

fn identifier(expr: &ast::Expr) -> Option<String> {
    let ast::Expr::PathExpr(path) = expr else {
        return None;
    };
    path.path()?
        .as_single_name_ref()
        .map(|name| name.text().to_string())
}

fn indent(node: &ra_ap_syntax::SyntaxNode) -> String {
    let mut prev = node.first_token().and_then(|token| token.prev_token());
    while let Some(token) = prev {
        if let Some((_, line)) = token.text().rsplit_once('\n') {
            return line.chars().take_while(|c| c.is_whitespace()).collect();
        }
        prev = token.prev_token();
    }
    String::new()
}

struct Arm {
    body: String,
    pattern: Option<&'static str>,
}

impl Arm {
    fn parse(block: ast::BlockExpr, entry: Entry, map: &str, key: &str) -> Option<Self> {
        let mut changes = Vec::new();
        let mut references = 0;
        for node in block.syntax().descendants() {
            // Only unshadowed paths with no competing accesses can move into entry().
            if ast::Pat::can_cast(node.kind())
                || ast::MacroCall::can_cast(node.kind())
                || ast::Item::can_cast(node.kind())
            {
                return None;
            }
            if let Some(path) = ast::PathExpr::cast(node.clone()) {
                let text = path.syntax().text();
                if text == "e" {
                    return None;
                }
                if text == map || text == key {
                    references += 1;
                }
            }
            let Some(call) = ast::MethodCallExpr::cast(node) else {
                continue;
            };
            if call.name_ref()?.text() != "insert" || identifier(&call.receiver()?)?.as_str() != map
            {
                continue;
            }
            let mut args = call.arg_list()?.args();
            if identifier(&args.next()?)? != key {
                return None;
            }
            let value = args.next()?;
            if args.next().is_some() {
                return None;
            }
            let insert = format!("e.insert({})", value.syntax().text());
            let replacement = match call.syntax().parent()?.kind() {
                ra_ap_syntax::SyntaxKind::EXPR_STMT => insert,
                ra_ap_syntax::SyntaxKind::STMT_LIST => match entry {
                    Entry::Occupied => format!("Some({insert})"),
                    Entry::Vacant => format!("{insert};\n{}None", indent(call.syntax())),
                },
                _ => return None,
            };
            let owner = call.syntax().ancestors().find_map(ast::BlockExpr::cast)?;
            if owner != block {
                let nested = owner.syntax().parent().and_then(ast::IfExpr::cast)?;
                if block.stmt_list()?.tail_expr()? != ast::Expr::IfExpr(nested) {
                    return None;
                }
            }
            changes.push((owner, call.syntax().text_range(), replacement));
        }
        if references != changes.len() * 2 {
            return None;
        }
        if let [first, second] = changes.as_slice() {
            if first.0 == second.0 || first.0 == block || second.0 == block {
                return None;
            }
        } else if changes.len() > 2 {
            return None;
        }
        let pattern = (!changes.is_empty()).then(|| entry.pattern());
        let mut body = block.syntax().text().to_string();
        for (_, range, text) in changes.into_iter().rev() {
            let relative = range - block.syntax().text_range().start();
            body.replace_range(
                usize::from(relative.start())..usize::from(relative.end()),
                &text,
            );
        }
        Some(Self { body, pattern })
    }
}

fn render(map: &str, key: &str, first: Arm, second: Arm, pad: &str) -> Option<String> {
    let lookup = format!("{map}.entry({key})");
    match (first.pattern, second.pattern) {
        (None, None) => None,
        (Some(p), None) => Some(format!(
            "if let {p} = {lookup} {} else {}",
            first.body, second.body
        )),
        (None, Some(p)) => Some(format!(
            "if let {p} = {lookup} {} else {}",
            second.body, first.body
        )),
        (Some(a), Some(b)) => {
            let left = first.body.replace('\n', "\n    ");
            let right = second.body.replace('\n', "\n    ");
            Some(format!(
                "match {lookup} {{\n{pad}    {a} => {left}\n{pad}    {b} => {right}\n{pad}}}"
            ))
        },
    }
}
