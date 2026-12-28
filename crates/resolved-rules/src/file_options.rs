//! Written file and I/O calls that need standard library identity evidence.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextSize, TextRange,
    ast::{self, HasArgList},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Definition, Facts, Origin, Owner, Type, Want};

use crate::{
    ineffective_open_options, non_octal_unix_permissions, nonsensical_open_options,
    permissions_set_readonly_false, seek_from_current, seek_to_start_instead_of_rewind,
    suspicious_open_options, unbuffered_bytes, unused_io_amount,
};

pub struct Site {
    candidate: Candidate,
    proof: Proof,
}

enum Proof {
    Semantic(Ask),
    Permission(Ask),
    Ineffective { open: Ask, write: Ask, append: Ask },
    OpenOptions { open: Ask, constructor: Ask },
}

impl Site {
    pub(crate) fn semantic(candidate: Candidate, range: TextRange, want: Want) -> Self {
        Self {
            candidate,
            proof: Proof::Semantic(crate::ask(range, want)),
        }
    }

    pub(crate) fn permission(candidate: Candidate, range: TextRange) -> Self {
        Self {
            candidate,
            proof: Proof::Permission(crate::ask(range, Want::Type)),
        }
    }

    #[must_use]
    pub fn target(&self) -> (TextRange, &'static whippy_levels::Lint<'static>) {
        (self.candidate.range, self.candidate.lint)
    }

    pub fn questions(&self) -> impl Iterator<Item = Ask> {
        let asks = match self.proof {
            Proof::Semantic(ask) | Proof::Permission(ask) => [Some(ask), None, None],
            Proof::OpenOptions { open, constructor } => [Some(open), Some(constructor), None],
            Proof::Ineffective {
                open,
                write,
                append,
            } => [Some(open), Some(write), Some(append)],
        };
        asks.into_iter().flatten()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let proven = match self.proof {
            Proof::Semantic(ask) => facts.holds(ask.span, ask.want),
            Proof::Permission(ask) => matches!(
                facts.type_of(ask.span),
                Some(Type::Adt { origin: Origin::Builtin, path, .. }) if path == "fs::Permissions"
            ),
            Proof::Ineffective {
                open,
                write,
                append,
            } => {
                inherent(facts, open) == Some(("fs::OpenOptions", "open"))
                    && inherent(facts, write) == Some(("fs::OpenOptions", "write"))
                    && inherent(facts, append) == Some(("fs::OpenOptions", "append"))
            },
            Proof::OpenOptions { open, constructor } => {
                inherent(facts, open) == Some(("fs::OpenOptions", "open"))
                    && matches!(
                        inherent(facts, constructor),
                        Some(("fs::OpenOptions", "new") | ("fs::File", "options"))
                    )
            },
        };
        proven.then_some(Candidate {
            lint: self.candidate.lint,
            range: self.candidate.range,
            message: self.candidate.message,
        })
    }
}

fn inherent(facts: &Facts, ask: Ask) -> Option<(&str, &str)> {
    let Definition::Method {
        owner: Owner::Inherent {
            origin: Origin::Builtin,
            path,
        },
        name,
    } = facts.definition(ask.span)?
    else {
        return None;
    };
    Some((path, name))
}

pub(crate) fn only_arg(call: &impl HasArgList) -> Option<ast::Expr> {
    let mut args = call.arg_list()?.args();
    let first = args.next()?;
    args.next().is_none().then_some(first)
}

pub(crate) fn unparenthesized(mut expr: ast::Expr) -> Option<ast::Expr> {
    while let ast::Expr::ParenExpr(paren) = expr {
        expr = paren.expr()?;
    }
    Some(expr)
}

#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Value {
    True,
    False,
    Unknown,
}

pub(crate) fn bool_value(expr: ast::Expr) -> Value {
    match unparenthesized(expr) {
        Some(ast::Expr::Literal(literal)) => match literal.kind() {
            ast::LiteralKind::Bool(true) => Value::True,
            ast::LiteralKind::Bool(false) => Value::False,
            _ => Value::Unknown,
        },
        _ => Value::Unknown,
    }
}

fn block_bool(mut expr: ast::Expr) -> Value {
    while let Some(ast::Expr::BlockExpr(block)) = unparenthesized(expr.clone()) {
        if block.statements().next().is_some()
            || block.unsafe_token().is_some()
            || block.const_token().is_some()
        {
            return Value::Unknown;
        }
        let Some(tail) = block.tail_expr() else {
            return Value::Unknown;
        };
        expr = tail;
    }
    bool_value(expr)
}

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
pub(crate) enum Flag {
    Append,
    Create,
    CreateNew,
    Read,
    Truncate,
    Write,
}

impl Flag {
    fn of(name: &str) -> Option<Self> {
        match name {
            "append" => Some(Self::Append),
            "create" => Some(Self::Create),
            "create_new" => Some(Self::CreateNew),
            "read" => Some(Self::Read),
            "truncate" => Some(Self::Truncate),
            "write" => Some(Self::Write),
            _ => None,
        }
    }
}

pub(crate) struct Setting {
    pub flag: Flag,
    pub range: TextRange,
    pub dot: Option<TextSize>,
    pub call: TextRange,
    pub value: Value,
    pub block_value: Value,
}

fn open_options(call: &ast::MethodCallExpr, sites: &mut Vec<Site>) -> Option<()> {
    only_arg(call)?;
    let range = call.syntax().text_range();
    let open = crate::ask(range, Want::Definition);
    let mut receiver = unparenthesized(call.receiver()?)?;
    let mut settings = Vec::new();
    let mut direct = true;
    while let ast::Expr::MethodCallExpr(setter) = receiver {
        if let Some((flag, name, arg)) = setter
            .name_ref()
            .and_then(|name| Some((Flag::of(name.text())?, name, only_arg(&setter)?)))
        {
            let start = name.syntax().text_range().start();
            settings.push(Setting {
                flag,
                call: setter.syntax().text_range(),
                range: TextRange::new(start, setter.syntax().text_range().end()),
                dot: setter
                    .dot_token()
                    .filter(|token| token.text_range().end() == start)
                    .map(|token| token.text_range().start()),
                value: bool_value(arg.clone()),
                block_value: block_bool(arg),
            });
        } else {
            direct = false;
        }
        receiver = unparenthesized(setter.receiver()?)?;
    }
    if let Some((candidate, write, append)) = ineffective_open_options::check(&settings) {
        sites.push(Site {
            candidate,
            proof: Proof::Ineffective {
                open,
                write: crate::ask(write, Want::Definition),
                append: crate::ask(append, Want::Definition),
            },
        });
    }
    if !direct || settings.is_empty() {
        return Some(());
    }
    let ast::Expr::CallExpr(call) = receiver else {
        return None;
    };
    let ast::Expr::PathExpr(path) = call.expr()? else {
        return None;
    };
    if !matches!(
        path.path()?.segment()?.name_ref()?.text(),
        "new" | "options"
    ) {
        return None;
    }
    let constructor = crate::ask(call.syntax().text_range(), Want::Definition);
    let mut candidates = Vec::new();
    nonsensical_open_options::check(range, &settings, &mut candidates);
    candidates.extend(suspicious_open_options::check(&settings));
    sites.extend(candidates.into_iter().map(|candidate| Site {
        candidate,
        proof: Proof::OpenOptions { open, constructor },
    }));
    Some(())
}

fn is_zero_seek(call: &ast::MethodCallExpr) -> bool {
    let Some(ast::Expr::CallExpr(arg)) = only_arg(call).and_then(unparenthesized) else {
        return false;
    };
    let Some(ast::Expr::Literal(literal)) = only_arg(&arg).and_then(unparenthesized) else {
        return false;
    };
    let ast::LiteralKind::IntNumber(number) = literal.kind() else {
        return false;
    };
    let (_, digits, suffix) = number.split_into_parts();
    suffix.is_empty()
        && digits.contains('0')
        && digits.bytes().all(|byte| matches!(byte, b'0' | b'_'))
}

pub fn lower(node: &SyntaxNode, sites: &mut Vec<Site>, supports: impl Fn((u32, u32)) -> bool) {
    match ast::Expr::cast(node.clone()) {
        Some(expr @ ast::Expr::CallExpr(_)) => {
            sites.extend(non_octal_unix_permissions::lower(&expr))
        },
        Some(ast::Expr::MethodCallExpr(call)) => {
            let Some(name) = call.name_ref() else { return };
            match name.text() {
                "open" => {
                    open_options(&call, sites);
                },
                "mode" | "set_mode" => sites.extend(non_octal_unix_permissions::lower(
                    &ast::Expr::MethodCallExpr(call),
                )),
                "set_readonly" => sites.extend(permissions_set_readonly_false::lower(&call)),
                "seek" if is_zero_seek(&call) => {
                    if supports((1, 51)) {
                        sites.push(seek_from_current::lower(&call));
                    }
                    if supports((1, 55)) {
                        sites.extend(seek_to_start_instead_of_rewind::lower(&call));
                    }
                },
                "bytes" => sites.extend(unbuffered_bytes::lower(&call)),
                "read" | "write" | "read_vectored" | "write_vectored" => {
                    sites.extend(unused_io_amount::lower(&call))
                },
                _ => {},
            }
        },
        _ => {},
    }
}

#[cfg(test)]
pub(crate) fn written_sites(source: &str, lint: &whippy_levels::Lint<'_>) -> Vec<String> {
    let parsed = ra_ap_syntax::SourceFile::parse(source, ra_ap_syntax::Edition::Edition2024);
    assert!(parsed.errors().is_empty());
    let mut candidates = Vec::new();
    for node in parsed.tree().syntax().descendants() {
        lower(&node, &mut candidates, |_| true);
    }
    candidates
        .iter()
        .filter_map(|site| {
            let (range, target) = site.target();
            (target.name == lint.name)
                .then(|| source.get(usize::from(range.start())..usize::from(range.end())))
                .flatten()
                .map(str::to_owned)
        })
        .collect()
}
