use ra_ap_syntax::ast::{HasArgList, HasGenericArgs};
use crate::iterator_map_site::{Method, Site};
use ra_ap_syntax::{AstNode, ast, ast::RangeItem};
use whippy_evidence::IteratorMap;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::infinite_iter",
    groups: &["clippy::all", "clippy::default", "clippy::correctness"],
    default: Level::Deny,
};

#[must_use]
pub fn lower(call: &ast::MethodCallExpr) -> Option<Site> {
    let method = Method::one_of(
        call,
        &[
            "count",
            "collect",
            "fold",
            "for_each",
            "partition",
            "max",
            "max_by",
            "max_by_key",
            "min",
            "min_by",
            "min_by_key",
            "sum",
            "product",
            "last",
        ],
    )?;
    if call
        .name_ref()
        .is_some_and(|name| name.text() == "collect")
        && !standard_collection(call)
    {
        return None;
    }
    infinite_source(crate::iterator_map_site::bare(call.receiver()?)?).then_some(())?;
    Some(Site::new(
        method.expression(),
        call.syntax().text_range(),
        IteratorMap::InfiniteConsumer,
        &LINT,
        "infinite iteration detected",
    ))
}

fn standard_collection(call: &ast::MethodCallExpr) -> bool {
    if let Some(arguments) = call.generic_arg_list() {
        let mut arguments = arguments.generic_args();
        if let Some(ast::GenericArg::TypeArg(type_argument)) = arguments.next()
            && arguments.next().is_none()
            && type_argument.ty().is_some_and(standard_collection_type)
        {
            return true;
        }
    }
    let mut parent = call.syntax().parent();
    while let Some(node) = parent {
        if let Some(local) = ast::LetStmt::cast(node.clone()) {
            return local.ty().is_some_and(standard_collection_type);
        }
        parent = node.parent();
    }
    false
}

fn standard_collection_type(ty: ast::Type) -> bool {
    let ast::Type::PathType(path) = ty else {
        return false;
    };
    path.path()
        .and_then(|path| path.segment())
        .and_then(|segment| segment.name_ref())
        .is_some_and(|name| {
            matches!(
                name.text(),
                "BinaryHeap"
                    | "BTreeMap"
                    | "BTreeSet"
                    | "HashMap"
                    | "HashSet"
                    | "LinkedList"
                    | "Vec"
                    | "VecDeque"
            )
        })
}

fn infinite_source(expression: ast::Expr) -> bool {
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "Only explicit unbounded sources and preserving adapters qualify"
    )]
    match expression {
        ast::Expr::CallExpr(repeat) => repeat
            .expr()
            .is_some_and(|path| path.syntax().text().to_string().contains("repeat")),
        ast::Expr::RangeExpr(range) => range.end().is_none(),
        ast::Expr::MethodCallExpr(call) => {
            let Some(name) = call.name_ref().map(|name| name.text().to_string()) else {
                return false;
            };
            if name == "cycle" {
                true
            } else if name == "chain" {
                call.receiver()
                    .and_then(crate::iterator_map_site::bare)
                    .is_some_and(infinite_source)
                    || call.arg_list().is_some_and(|args| {
                        args.args()
                            .next()
                            .and_then(crate::iterator_map_site::bare)
                            .is_some_and(infinite_source)
                    })
            } else if name == "flat_map" {
                call.arg_list().is_some_and(|args| {
                    args.args()
                        .next()
                        .and_then(|arg| {
                            let ast::Expr::ClosureExpr(closure) = arg else {
                                return None;
                            };
                            closure.body()
                        })
                        .is_some_and(infinite_source)
                })
            } else if name == "zip" {
                call.receiver()
                    .and_then(crate::iterator_map_site::bare)
                    .is_some_and(infinite_source)
                    && call.arg_list().is_some_and(|args| {
                        args.args()
                            .next()
                            .and_then(crate::iterator_map_site::bare)
                            .is_some_and(infinite_source)
                    })
            } else if matches!(
                name.as_str(),
                "map"
                    | "by_ref"
                    | "filter"
                    | "filter_map"
                    | "skip"
                    | "skip_while"
                    | "inspect"
                    | "enumerate"
                    | "cloned"
                    | "rev"
                    | "peekable"
                    | "fuse"
            ) {
                call.receiver()
                    .and_then(crate::iterator_map_site::bare)
                    .is_some_and(infinite_source)
            } else {
                false
            }
        },
        ast::Expr::ParenExpr(paren) => paren.expr().is_some_and(infinite_source),
        ast::Expr::BlockExpr(block) if block.statements().next().is_none() => {
            block.tail_expr().is_some_and(infinite_source)
        },
        _ => false,
    }
}

#[cfg(test)]
#[path = "tests/infinite_iter.rs"]
mod tests;
