use crate::collection_expression::{one_argument, ungroup};
use ra_ap_syntax::{ast, AstNode, TextRange};
use whippy_candidate::Candidate;
use whippy_evidence::{collection_use::CollectionUse, Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::set_contains_or_insert",
    groups: &["clippy::all", "clippy::nursery"],
    default: whippy_levels::Level::Allow,
};

#[derive(Clone, Copy)]
pub struct Site {
    pub ranges: [TextRange; 2],
    contains_hash: Ask,
    contains_btree: Ask,
    insert_hash: Ask,
    insert_btree: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(branch: &ast::IfExpr) -> Option<Self> {
        let mut condition = branch.condition()?.expr()?;
        while let Some(prefix) =
            ast::PrefixExpr::cast(ungroup(condition.clone())?.syntax().clone())
        {
            if prefix.op_kind()? != ast::UnaryOp::Not {
                return None;
            }
            condition = prefix.expr()?;
        }
        let contains = call(&condition, "contains")?;
        let contains_value = one_argument(&contains)?;
        let contains_receiver = contains.receiver()?;
        let then_branch = branch.then_branch()?;
        let mut candidate = None;
        for node in then_branch.syntax().descendants() {
            if ast::CallExpr::can_cast(node.kind()) {
                return None;
            }
            if !ast::MethodCallExpr::can_cast(node.kind()) {
                continue;
            }
            let Some(insert) = ast::MethodCallExpr::cast(node) else {
                continue;
            };
            let Some(name) = insert.name_ref() else {
                continue;
            };
            let Some(receiver) = insert.receiver() else {
                continue;
            };
            if same_expr(&contains_receiver, &receiver)
                && name.text() == "insert"
                && one_argument(&insert).is_some_and(|value| same_expr(&contains_value, &value))
            {
                candidate = Some(insert);
                break;
            }
            if same_expr(&contains_receiver, &receiver) && name.text() != "contains" {
                return None;
            }
        }
        let insert = candidate?;
        Some(Self {
            ranges: [method_span(&contains)?, method_span(&insert)?],
            contains_hash: crate::ask(
                contains.syntax().text_range(),
                Want::CollectionUse(CollectionUse::HashSetContains),
            ),
            contains_btree: crate::ask(
                contains.syntax().text_range(),
                Want::CollectionUse(CollectionUse::BTreeSetContains),
            ),
            insert_hash: crate::ask(
                insert.syntax().text_range(),
                Want::CollectionUse(CollectionUse::HashSetInsert),
            ),
            insert_btree: crate::ask(
                insert.syntax().text_range(),
                Want::CollectionUse(CollectionUse::BTreeSetInsert),
            ),
        })
    }

    #[must_use]
    pub fn asks(self) -> [Ask; 4] {
        [
            self.contains_hash,
            self.contains_btree,
            self.insert_hash,
            self.insert_btree,
        ]
    }

    #[must_use]
    pub fn check(self, facts: &Facts) -> Option<Candidate> {
        let hash = facts.holds(self.contains_hash.span, self.contains_hash.want)
            && facts.holds(self.insert_hash.span, self.insert_hash.want);
        let btree = facts.holds(self.contains_btree.span, self.contains_btree.want)
            && facts.holds(self.insert_btree.span, self.insert_btree.want);
        (hash || btree).then_some(Candidate {
            range: self.ranges[0],
            lint: &LINT,
            message: if hash {
                "usage of `HashSet::insert` after `HashSet::contains`"
            } else {
                "usage of `BTreeSet::insert` after `BTreeSet::contains`"
            },
        })
    }
}

fn call(expr: &ast::Expr, name: &str) -> Option<ast::MethodCallExpr> {
    let ast::Expr::MethodCallExpr(call) = ungroup(expr.clone())? else {
        return None;
    };
    (call.name_ref()?.text() == name).then_some(call)
}

fn method_span(call: &ast::MethodCallExpr) -> Option<TextRange> {
    Some(TextRange::new(
        call.name_ref()?.syntax().text_range().start(),
        call.arg_list()?.syntax().text_range().end(),
    ))
}

fn same_expr(left: &ast::Expr, right: &ast::Expr) -> bool {
    normalize(left.clone()).is_some_and(|left| {
        normalize(right.clone()).is_some_and(|right| left.syntax().text() == right.syntax().text())
    })
}

fn normalize(mut expr: ast::Expr) -> Option<ast::Expr> {
    loop {
        expr = ungroup(expr)?;
        match expr {
            ast::Expr::RefExpr(reference) => expr = reference.expr()?,
            ast::Expr::PrefixExpr(prefix) if prefix.op_kind()? == ast::UnaryOp::Deref => {
                expr = prefix.expr()?
            },
            other => return Some(other),
        }
    }
}

