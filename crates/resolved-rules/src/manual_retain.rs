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
    target: Target,
}

enum Target {
    Collection {
        map_parameters: bool,
        support: RetainSupport,
    },
    Text,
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
        let (filter, input) = filter_input(nullary(assignment.rhs()?, "collect")?)?;
        if filter.name_ref()?.text() != "filter" {
            return None;
        }
        let mut args = filter.arg_list()?.args();
        let ast::Expr::ClosureExpr(closure) = args.next()? else {
            return None;
        };
        let mut params = closure.param_list()?.params();
        let pat = params.next()?.pat()?;
        let node = assignment.syntax();
        let (method, target) = match input {
            Input::Owned => (
                "into_iter",
                Target::Collection {
                    map_parameters: map_parameters(pat),
                    support: RetainSupport::at(node),
                },
            ),
            Input::Borrowed
                if matches!(pat, ast::Pat::RefPat(_))
                    || matches!(pat, ast::Pat::TuplePat(ref pair) if pair.fields().count() == 2) =>
            {
                (
                    "iter",
                    Target::Collection {
                        map_parameters: false,
                        support: RetainSupport::at(node),
                    },
                )
            },
            Input::Characters
                if matches!(pat, ast::Pat::RefPat(_)) && supports_at(node, (1, 26)) =>
            {
                ("chars", Target::Text)
            },
            Input::Characters | Input::Borrowed => return None,
        };
        let receiver = nullary(filter.receiver()?, method)?;
        if args.next().is_some()
            || params.next().is_some()
            || simple_name(&receiver)?.text() != dest.text()
        {
            return None;
        }
        Some(Self {
            range: code_range(node),
            receiver: receiver.syntax().text_range(),
            target,
        })
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        ask(self.receiver, Want::Type)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ty = facts.answer(self.ask().span, Want::Type);
        let available = match self.target {
            Target::Text => container_type::is_builtin(ty, &["string::String"]),
            Target::Collection {
                map_parameters,
                ref support,
            } => {
                let collection = container_type::is_builtin(
                    ty,
                    &["vec::Vec", "collections::vec_deque::VecDeque"],
                ) || (*support >= RetainSupport::Heap
                    && container_type::is_builtin(ty, &["collections::binary_heap::BinaryHeap"]))
                    || (*support >= RetainSupport::Tree
                        && container_type::is_builtin(
                            ty,
                            &[
                                "collections::btree::map::BTreeMap",
                                "collections::btree::set::BTreeSet",
                            ],
                        ))
                    || (*support >= RetainSupport::Hash
                        && container_type::is_builtin(
                            ty,
                            &[
                                "collections::hash::map::HashMap",
                                "collections::hash::set::HashSet",
                            ],
                        ));
                collection && (map_parameters || !container_type::is_map(ty))
            },
        };
        available.then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "this expression can be written more simply using `.retain()`",
        })
    }
}

impl RetainSupport {
    fn at(node: &ra_ap_syntax::SyntaxNode) -> Self {
        if supports_at(node, (1, 70)) {
            RetainSupport::Heap
        } else if supports_at(node, (1, 53)) {
            RetainSupport::Tree
        } else if supports_at(node, (1, 18)) {
            RetainSupport::Hash
        } else {
            RetainSupport::Sequence
        }
    }
}

enum Input {
    Owned,
    Borrowed,
    Characters,
}

fn filter_input(expr: ast::Expr) -> Option<(ast::MethodCallExpr, Input)> {
    let ast::Expr::MethodCallExpr(call) = expr else {
        return None;
    };
    let name = call.name_ref()?;
    let input = match name.text() {
        "filter" => return Some((call, Input::Owned)),
        "copied" | "cloned" => Input::Borrowed,
        "to_owned" => Input::Characters,
        _ => return None,
    };
    let ast::Expr::MethodCallExpr(filter) = nullary(ast::Expr::MethodCallExpr(call), name.text())?
    else {
        return None;
    };
    Some((filter, input))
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
    let (Some(key), Some(value), None) = (fields.next(), fields.next(), fields.next()) else {
        return false;
    };
    let binding =
        |field: &ast::Pat| matches!(field, ast::Pat::IdentPat(name) if name.at_token().is_none());
    (binding(&key) && (binding(&value) || matches!(value, ast::Pat::WildcardPat(_))))
        || (matches!(key, ast::Pat::WildcardPat(_)) && binding(&value))
}

#[cfg(test)]
#[path = "tests/manual_retain.rs"]
mod tests;
