//! Recognize an assignment that rebuilds its source through a single filter.
use crate::{ask, code_range, container_type, vector::simple_name, written_msrv::supports_at};
use ra_ap_syntax::{
    AstNode, TextRange, ast,
    ast::{HasArgList, HasGenericArgs},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_retain",
    groups: &["clippy::all", "clippy::default", "clippy::perf"],
    default: Level::Warn,
};

pub struct Site {
    pub range: TextRange,
    receiver: TextRange,
    map_parameters: bool,
    support: RetainSupport,
}

// Each release also supports the collection families enabled by older releases.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum RetainSupport {
    Sequence,
    Hash,
    Tree,
    Heap,
}

impl Site {
    #[must_use]
    pub fn lower(assignment: &ast::BinExpr) -> Option<Self> {
        if assignment.op_kind()? != (ast::BinaryOp::Assignment { op: None }) {
            return None;
        }
        let dest = simple_name(&assignment.lhs()?)?;
        let ast::Expr::MethodCallExpr(filter) = nullary(assignment.rhs()?, "collect")? else {
            return None;
        };
        if filter.name_ref()?.text() != "filter" {
            return None;
        }
        let mut args = filter.arg_list()?.args();
        let ast::Expr::ClosureExpr(closure) = args.next()? else {
            return None;
        };
        let mut params = closure.param_list()?.params();
        let pat = params.next()?.pat()?;
        let receiver = nullary(filter.receiver()?, "into_iter")?;
        if args.next().is_some()
            || params.next().is_some()
            || simple_name(&receiver)?.text() != dest.text()
        {
            return None;
        }
        let node = assignment.syntax();
        let support = if supports_at(node, (1, 70)) {
            RetainSupport::Heap
        } else if supports_at(node, (1, 53)) {
            RetainSupport::Tree
        } else if supports_at(node, (1, 18)) {
            RetainSupport::Hash
        } else {
            RetainSupport::Sequence
        };
        Some(Self {
            range: code_range(node),
            receiver: receiver.syntax().text_range(),
            map_parameters: map_parameters(pat),
            support,
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        ask(self.receiver, Want::Type)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ty = facts.answer(self.ask().span, Want::Type);
        let available =
            container_type::is_builtin(ty, &["vec::Vec", "collections::vec_deque::VecDeque"])
                || (self.support >= RetainSupport::Heap
                    && container_type::is_builtin(ty, &["collections::binary_heap::BinaryHeap"]))
                || (self.support >= RetainSupport::Tree
                    && container_type::is_builtin(
                        ty,
                        &[
                            "collections::btree::map::BTreeMap",
                            "collections::btree::set::BTreeSet",
                        ],
                    ))
                || (self.support >= RetainSupport::Hash
                    && container_type::is_builtin(
                        ty,
                        &[
                            "collections::hash::map::HashMap",
                            "collections::hash::set::HashSet",
                        ],
                    ));
        (available && (self.map_parameters || !container_type::is_map(ty))).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this expression can be written more simply using `.retain()`",
        })
    }
}

fn nullary(expr: ast::Expr, name: &str) -> Option<ast::Expr> {
    let ast::Expr::MethodCallExpr(call) = expr else {
        return None;
    };
    if call.name_ref()?.text() != name
        || call.generic_arg_list().is_some()
        || call.arg_list()?.args().next().is_some()
    {
        return None;
    }
    call.receiver()
}

fn map_parameters(pat: ast::Pat) -> bool {
    let ast::Pat::TuplePat(tuple) = pat else {
        return false;
    };
    let mut fields = tuple.fields();
    let mut bindings = 0;
    for _ in 0..2 {
        match fields.next() {
            Some(ast::Pat::IdentPat(binding)) if binding.at_token().is_none() => bindings += 1,
            Some(ast::Pat::WildcardPat(_)) => {},
            _ => return false,
        }
    }
    fields.next().is_none() && bindings > 0
}

#[cfg(test)]
#[path = "tests/manual_retain.rs"]
mod tests;
