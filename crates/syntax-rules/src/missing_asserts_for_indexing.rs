//! Checks a narrow written subset of repeated direct slice indexing.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast, Edition,
    ast::{HasName, HasArgList, RangeItem, RangeOp},
};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::missing_asserts_for_indexing",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Finding {
    pub candidate: Candidate,
    pub primary_spans: Vec<TextRange>,
    pub edit_range: TextRange,
    pub replacement: String,
}

#[derive(Clone, Copy)]
enum Bound {
    Greater,
    GreaterEqual,
    Less,
    LessEqual,
    Equal,
}

enum Style {
    Compare,
    Equal,
    DebugEqual,
}

struct Guard {
    name: String,
    literal: usize,
    bound: Bound,
    range: TextRange,
    style: Style,
}

struct Access {
    name: String,
    index: usize,
    range: TextRange,
}

/// Returns written candidates for a function syntax node. Only direct named
/// slice parameters, literal guards and literal indexes are considered.
#[must_use]
pub fn check(node: &SyntaxNode) -> Vec<Finding> {
    if !ast::Fn::can_cast(node.kind()) {
        return Vec::new();
    }
    let Some(function) = ast::Fn::cast(node.clone()) else {
        return Vec::new();
    };
    let Some(body) = function.body() else {
        return Vec::new();
    };
    let parameters: Vec<_> = function
        .param_list()
        .into_iter()
        .flat_map(|list| list.params())
        .filter_map(|parameter| {
            let ast::Type::RefType(reference) = parameter.ty()? else {
                return None;
            };
            let ast::Type::SliceType(_) = reference.ty()? else {
                return None;
            };
            let ast::Pat::IdentPat(binding) = parameter.pat()? else {
                return None;
            };
            Some(binding.name()?.text().to_string())
        })
        .collect();
    if parameters.is_empty() {
        return Vec::new();
    }
    let mut accesses = Vec::new();
    let mut guards = Vec::new();
    for child in body.syntax().descendants() {
        if ast::ClosureExpr::can_cast(child.kind())
            || ast::LoopExpr::can_cast(child.kind())
            || ast::WhileExpr::can_cast(child.kind())
            || ast::ForExpr::can_cast(child.kind())
            || ast::IfExpr::can_cast(child.kind())
            || ast::MatchExpr::can_cast(child.kind())
            || ast::Fn::can_cast(child.kind())
            || ast::MacroRules::can_cast(child.kind())
            || (ast::BlockExpr::can_cast(child.kind()) && child != *body.syntax())
        {
            return Vec::new();
        }
        if let Some(index) = ast::IndexExpr::cast(child.clone()) {
            accesses.extend(access(index));
        } else if let Some(call) = ast::MacroCall::cast(child) {
            guards.extend(guard(&call));
        }
    }
    if guards.is_empty() || accesses.len() < 2 {
        return Vec::new();
    }
    let mut output = Vec::new();
    for name in parameters {
        let mut same = guards.iter().filter(|guard| guard.name == name);
        let Some(guard) = same.next() else { continue };
        if same.next().is_some()
            || body
                .syntax()
                .descendants()
                .filter_map(ast::IdentPat::cast)
                .any(|pat| pat.name().is_some_and(|binding| binding.text() == name))
        {
            continue;
        }
        let relevant: Vec<_> = accesses
            .iter()
            .filter(|access| access.name == name)
            .collect();
        let Some(first) = relevant.first() else {
            continue;
        };
        if guard.range.end() > first.range.start() {
            continue;
        }
        let Some(maximum) = relevant.iter().map(|access| access.index).max() else {
            continue;
        };
        if first.index == maximum {
            continue;
        }
        let covered = match guard.bound {
            Bound::Greater => guard.literal >= maximum,
            Bound::GreaterEqual => guard.literal > maximum,
            Bound::Less | Bound::LessEqual => false,
            Bound::Equal => guard.literal > maximum,
        };
        if covered {
            continue;
        }
        let Some(required) = maximum.checked_add(1) else {
            continue;
        };
        let primary_spans: Vec<TextRange> = relevant.iter().map(|access| access.range).collect();
        let Some(first_span) = primary_spans.iter().copied().next() else {
            continue;
        };
        let replacement = match guard.style {
            Style::Equal => format!("assert_eq!({name}.len(), {required})"),
            Style::DebugEqual => format!("debug_assert_eq!({name}.len(), {required})"),
            Style::Compare if matches!(guard.bound, Bound::Equal) => {
                format!("assert!({name}.len() == {required})")
            },
            Style::Compare => format!("assert!({name}.len() > {maximum})"),
        };
        output.push(Finding {
            candidate: Candidate {
                lint: &LINT,
            range: first_span,
                message: "indexing into a slice multiple times with an `assert` that does not cover the highest index",
            },
            primary_spans,
            edit_range: guard.range,
            replacement,
        });
    }
    if !output.is_empty()
        && node.ancestors().last().is_some_and(|root| {
            root.descendants()
                .filter_map(ast::MacroRules::cast)
                .filter_map(|mac| mac.name())
                .any(|name| matches!(name.text(), "assert" | "assert_eq" | "debug_assert_eq"))
        })
    {
        return Vec::new();
    }
    output
}

fn literal(expr: &ast::Expr) -> Option<usize> {
    let ast::Expr::Literal(lit) = expr else {
        return None;
    };
    let ast::LiteralKind::IntNumber(number) = lit.kind() else {
        return None;
    };
    usize::try_from(number.value().ok()?).ok()
}

fn local(expr: ast::Expr) -> Option<String> {
    let ast::Expr::PathExpr(path) = expr else {
        return None;
    };
    Some(path.path()?.as_single_name_ref()?.text().to_string())
}

fn access(index: ast::IndexExpr) -> Option<Access> {
    let name = local(index.base()?)?;
    let upper = match index.index()? {
        ast::Expr::RangeExpr(range) => {
            let end = literal(&range.end()?)?;
            match range.op_kind()? {
                RangeOp::Exclusive => end.checked_sub(1)?,
                RangeOp::Inclusive => end,
            }
        },
        expr => literal(&expr)?,
    };
    Some(Access {
        name,
        index: upper,
        range: index.syntax().text_range(),
    })
}

fn length(expr: ast::Expr) -> Option<String> {
    let ast::Expr::MethodCallExpr(method) = expr else {
        return None;
    };
    if method.name_ref()?.text() != "len" || method.arg_list()?.args().next().is_some() {
        return None;
    }
    local(method.receiver()?)
}

fn guard(call: &ast::MacroCall) -> Option<Guard> {
    let style = match call.path()?.as_single_name_ref()?.text() {
        "assert" => Style::Compare,
        "assert_eq" => Style::Equal,
        "debug_assert_eq" => Style::DebugEqual,
        _ => return None,
    };
    let parsed = ast::Expr::parse(
        &call.token_tree()?.syntax().text().to_string(),
        Edition::CURRENT,
    );
    if !parsed.errors().is_empty() {
        return None;
    }
    let (left, right, operator) = match (&style, parsed.tree()) {
        (Style::Compare, ast::Expr::ParenExpr(paren)) => {
            let ast::Expr::BinExpr(binary) = paren.expr()? else {
                return None;
            };
            (
                binary.lhs()?,
                binary.rhs()?,
                binary.op_token()?.text().to_owned(),
            )
        },
        (Style::Equal | Style::DebugEqual, ast::Expr::TupleExpr(tuple)) => {
            let mut args = tuple.fields();
            let pair = (args.next()?, args.next()?, "==".to_owned());
            if args.next().is_some() {
                return None;
            }
            pair
        },
        _ => return None,
    };
    let (name, literal, reversed) = if let Some(n) = literal(&left) {
        (length(right)?, n, true)
    } else {
        (length(left)?, literal(&right)?, false)
    };
    let bound = match (operator.as_str(), reversed) {
        (">", false) | ("<", true) => Bound::Greater,
        (">=", false) | ("<=", true) => Bound::GreaterEqual,
        ("<", false) | (">", true) => Bound::Less,
        ("<=", false) | (">=", true) => Bound::LessEqual,
        ("==", _) => Bound::Equal,
        _ => return None,
    };
    Some(Guard {
        name,
        literal,
        bound,
        style,
        range: call.syntax().text_range(),
    })
}
