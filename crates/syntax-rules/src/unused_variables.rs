//! Ask about a parameter only when its spelling is absent or an identity
//! function could prove an unfulfilled expectation.
use std::collections::{BTreeMap, BTreeSet};
use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "unused_variables",
    groups: &["unused"],
    default: Level::Warn,
};

enum Use {
    Absent,
    Identity(TextRange),
}

pub struct Parameter {
    pub range: TextRange,
    usage: Use,
}

fn simple(param: &ast::Param) -> Option<ast::Name> {
    if param.attrs().next().is_some() {
        return None;
    }
    let ast::Pat::IdentPat(binding) = param.pat()? else {
        return None;
    };
    if binding.at_token().is_some()
        || binding.ref_token().is_some()
        || binding.mut_token().is_some()
        || binding.attrs().next().is_some()
    {
        return None;
    }
    binding.name()
}

fn lower(node: &SyntaxNode, text: &str) -> Option<Vec<Parameter>> {
    let function = ast::Fn::cast(node.clone())?;
    if !matches!(
        node.parent()?.kind(),
        SyntaxKind::SOURCE_FILE | SyntaxKind::ITEM_LIST
    ) || function.abi().is_some()
    {
        return None;
    }
    let mut expectation = false;
    for attr in function.attrs() {
        match attr.simple_name().as_deref() {
            Some("expect") => expectation = true,
            Some("allow" | "warn" | "deny" | "forbid" | "doc" | "cfg" | "inline" | "must_use") => {
            },
            _ => return None,
        }
    }
    let body = function.body()?;
    let list = function.param_list()?;
    let identity = expectation && list.params().nth(1).is_none();
    let mut names = BTreeMap::new();
    for name in list.params().filter_map(|param| simple(&param)) {
        let range = name.syntax().text_range();
        let spelling = text.get(usize::from(range.start())..usize::from(range.end()))?;
        let ident = spelling.strip_prefix("r#").unwrap_or(spelling);
        if ident.starts_with('_') || !ident.is_ascii() {
            continue;
        }
        if identity && crate::spelling(body.syntax(), &["{", spelling, "}"]) {
            let attributes =
                TextRange::new(node.text_range().start(), crate::item_span(node)?.start());
            return Some(vec![Parameter {
                range,
                usage: Use::Identity(attributes),
            }]);
        }
        names.insert(ident, range);
    }
    // Walk once per body. Include macro tokens and possible format captures.
    for token in body
        .syntax()
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
    {
        if names.is_empty() {
            return None;
        }
        if token.kind() == SyntaxKind::IDENT {
            let spelling = token.text();
            // A non-ASCII spelling can normalize to an ASCII identifier.
            if !spelling.is_ascii() {
                return None;
            }
            names.remove(spelling.strip_prefix("r#").unwrap_or(spelling));
        } else if token.kind() == SyntaxKind::STRING {
            let literal = token.text();
            if !literal.is_ascii() || literal.contains('\\') {
                return None;
            }
            names.retain(|name, _| !literal.contains(name));
        }
    }
    Some(
        names
            .into_values()
            .map(|range| Parameter {
                range,
                usage: Use::Absent,
            })
            .collect(),
    )
}

impl Parameter {
    pub fn collect(node: &SyntaxNode, text: &str, parameters: &mut Vec<Self>) {
        if ast::Fn::can_cast(node.kind())
            && let Some(found) = lower(node, text)
        {
            parameters.extend(found);
        }
    }

    #[must_use]
    pub fn ask(&self) -> Ask {
        Ask {
            span: Span {
                start: self.range.start().into(),
                end: self.range.end().into(),
            },
            want: Want::Parameter,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (matches!(self.usage, Use::Absent) && facts.holds(self.ask().span, Want::Parameter))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "unused variable",
            })
    }

    pub(super) fn proves_read(&self, range: TextRange, facts: &Facts) -> bool {
        matches!(self.usage, Use::Identity(attrs) if attrs.contains_range(range))
            && facts.holds(self.ask().span, Want::Parameter)
    }
}

/// One index per parsed file. Populate a module only on its first candidate call.
#[derive(Default)]
pub struct LocalFunctions(std::collections::HashMap<TextRange, BTreeSet<String>>);

impl LocalFunctions {
    fn contains(&mut self, parent: &SyntaxNode, name: &str) -> bool {
        self.0
            .entry(parent.text_range())
            .or_insert_with(|| {
                parent
                    .children()
                    .filter_map(ast::Fn::cast)
                    .filter_map(|defined| {
                        let ast::Type::PathType(return_type) = defined.ret_type()?.ty()? else {
                            return None;
                        };
                        if defined.async_token().is_some()
                            || return_type.path()?.as_single_name_ref()?.text() != "u8"
                        {
                            return None;
                        }
                        Some(defined.name()?.text().to_string())
                    })
                    .collect()
            })
            .contains(name)
    }
}

/// Direct integer literals and simple sibling calls in unambiguous bodies.
#[must_use]
pub fn locals(node: &SyntaxNode, function_cache: &mut LocalFunctions) -> Vec<TextRange> {
    let Some(function) = ast::Fn::cast(node.clone()) else {
        return Vec::new();
    };
    if !matches!(
        node.parent().map(|parent| parent.kind()),
        Some(SyntaxKind::SOURCE_FILE | SyntaxKind::ITEM_LIST)
    ) || function.abi().is_some()
    {
        return Vec::new();
    }
    let Some(body) = function.body() else {
        return Vec::new();
    };
    if function.attrs().any(|attr| {
        !matches!(
            attr.simple_name().as_deref(),
            Some("allow" | "warn" | "deny" | "forbid" | "expect" | "doc" | "inline" | "must_use")
        )
    }) {
        return Vec::new();
    }
    let Some(statements) = body.stmt_list() else {
        return Vec::new();
    };
    let Some(parent) = node.parent() else {
        return Vec::new();
    };
    let shadowed = std::cell::LazyCell::new(|| {
        node.descendants()
            .skip(1)
            .filter_map(|n| {
                if let Some(binding) = ast::IdentPat::cast(n.clone()) {
                    binding.name()
                } else {
                    ast::Fn::cast(n)?.name()
                }
            })
            .map(|name| name.text().to_string())
            .collect::<BTreeSet<_>>()
    });
    let mut candidates = BTreeMap::<String, TextRange>::new();
    for statement in statements.statements() {
        let ast::Stmt::LetStmt(local) = statement else {
            continue;
        };
        let Some(ast::Pat::IdentPat(binding)) = local.pat() else {
            continue;
        };
        if binding.at_token().is_some()
            || binding.ref_token().is_some()
            || binding.mut_token().is_some()
            || binding.attrs().next().is_some()
            || local
                .attrs()
                .any(|attr| matches!(attr.simple_name().as_deref(), Some("cfg" | "cfg_attr")))
        {
            continue;
        }
        let Some(name) = binding.name() else {
            continue;
        };
        let Some(initializer) = local.initializer() else {
            continue;
        };
        let eligible = match initializer {
            ast::Expr::Literal(literal) => {
                matches!(literal.kind(), ast::LiteralKind::IntNumber(_))
            },
            ast::Expr::CallExpr(call) => {
                let Some(ast::Expr::PathExpr(path)) = call.expr() else {
                    continue;
                };
                let Some(name) = path.path().and_then(|path| path.as_single_name_ref()) else {
                    continue;
                };
                function_cache.contains(&parent, name.text()) && !shadowed.contains(name.text())
            },
            _ => false,
        };
        if !eligible {
            continue;
        }
        let raw = name.syntax().text().to_string();
        let spelling = raw.strip_prefix("r#").unwrap_or(&raw);
        if spelling.starts_with('_') || !spelling.is_ascii() {
            continue;
        }
        candidates.insert(spelling.to_owned(), name.syntax().text_range());
    }

    if candidates.is_empty() {
        return Vec::new();
    }
    // Walk tokens once only for bodies with candidates. A repeated name
    // (including a parameter or rebinding) makes the proof inconclusive.
    for element in node.descendants_with_tokens() {
        if candidates.is_empty() {
            break;
        }
        match element {
            NodeOrToken::Node(part) => {
                if ast::MacroCall::can_cast(part.kind())
                    || ast::ClosureExpr::can_cast(part.kind())
                    || ast::Attr::cast(part).is_some_and(|attr| {
                        matches!(attr.simple_name().as_deref(), Some("cfg" | "cfg_attr"))
                    })
                {
                    return Vec::new();
                }
            },
            NodeOrToken::Token(token) if token.kind() == SyntaxKind::IDENT => {
                if !token.text().is_ascii() {
                    return Vec::new();
                }
                let spelling = token.text().strip_prefix("r#").unwrap_or(token.text());
                if candidates
                    .get(spelling)
                    .is_some_and(|range| *range != token.text_range())
                {
                    candidates.remove(spelling);
                }
            },
            NodeOrToken::Token(_) => {},
        }
    }
    candidates.into_values().collect()
}

#[must_use]
pub fn local_question(range: TextRange) -> Ask {
    Ask {
        span: Span {
            start: range.start().into(),
            end: range.end().into(),
        },
        want: Want::WrittenIdentifierBinding,
    }
}

#[must_use]
pub fn local(range: TextRange, facts: &Facts) -> Option<Candidate> {
    let ask = local_question(range);
    facts.holds(ask.span, ask.want).then_some(Candidate {
        lint: &LINT,
        range,
        message: "unused variable",
    })
}

#[cfg(test)]
#[path = "tests/unused_variables.rs"]
mod tests;
