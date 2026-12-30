//! Read compile-free output-macro facts from one checked Git source.
use std::collections::BTreeMap;
use ra_ap_syntax::{
    AstNode, Edition, SourceFile, SyntaxNode, TextRange,
    ast::{self, HasAttrs, HasName},
};
use whippy_invocation_rules::{print_stderr, print_stdout};
use whippy_levels::{Level, Levels, Lint};
use crate::diagnostic::{Position, Severity};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Stream {
    Stdout,
    Stderr,
}

impl Stream {
    pub(crate) fn lint(self) -> &'static Lint<'static> {
        match self {
            Self::Stdout => &print_stdout::LINT,
            Self::Stderr => &print_stderr::LINT,
        }
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Segment {
    Module(String),
    Inherent(String),
    Function(String),
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Owner(Vec<Segment>);

impl std::fmt::Display for Owner {
    fn fmt(&self, output: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (index, segment) in self.0.iter().enumerate() {
            if index != 0 {
                write!(output, "::")?;
            }
            match segment {
                Segment::Module(name) | Segment::Function(name) => write!(output, "{name}")?,
                Segment::Inherent(name) => write!(output, "impl {name}")?,
            }
        }
        Ok(())
    }
}

fn owner(node: &SyntaxNode) -> Option<Owner> {
    let mut segments = Vec::new();
    for parent in node.ancestors().skip(1) {
        if let Some(function) = ast::Fn::cast(parent.clone()) {
            segments.push(Segment::Function(function.name()?.text().to_string()));
        } else if let Some(implementation) = ast::Impl::cast(parent.clone()) {
            if implementation.trait_().is_some() {
                return None;
            }
            segments.push(Segment::Inherent(
                implementation.self_ty()?.syntax().text().to_string(),
            ));
        } else if let Some(module) = ast::Module::cast(parent) {
            segments.push(Segment::Module(module.name()?.text().to_string()));
        }
    }
    if !matches!(segments.first(), Some(Segment::Function(_))) {
        return None;
    }
    segments.reverse();
    Some(Owner(segments))
}

pub(crate) struct Emission {
    pub(crate) severity: Severity,
    pub(crate) position: Position,
    pub(crate) message: &'static str,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error(transparent)]
    Source(#[from] whippy_source::SourceError),
    #[error(transparent)]
    Scope(#[from] whippy_scopes::Error),
}

#[derive(Default)]
pub(crate) struct PrintFacts {
    pub(crate) groups: BTreeMap<(Stream, Owner), Vec<Emission>>,
    pub(crate) incomplete: bool,
}

fn stream(name: &str) -> Option<(Stream, &'static str)> {
    match name {
        "print" => Some((Stream::Stdout, "use of `print!`")),
        "println" => Some((Stream::Stdout, "use of `println!`")),
        "eprint" => Some((Stream::Stderr, "use of `eprint!`")),
        "eprintln" => Some((Stream::Stderr, "use of `eprintln!`")),
        _ => None,
    }
}

fn named_scope(node: &SyntaxNode) -> impl Iterator<Item = ast::AnyHasAttrs> {
    node.ancestors().filter_map(ast::AnyHasAttrs::cast)
}

fn uncertain_attributes(node: &SyntaxNode) -> bool {
    named_scope(node)
        .flat_map(|scope| scope.attrs())
        .filter_map(|attr| attr.path()?.segment()?.name_ref())
        .any(|name| {
            matches!(
                name.text(),
                "cfg" | "cfg_attr" | "macro_use" | "no_std" | "no_implicit_prelude"
            )
        })
}

fn shadows(root: &SyntaxNode) -> Vec<(String, TextRange, TextRange)> {
    root.descendants()
        .filter_map(ast::MacroRules::cast)
        .filter_map(|rule| {
            let name = rule.name()?;
            stream(name.text())?;
            Some((
                name.text().to_string(),
                rule.syntax().parent()?.text_range(),
                rule.syntax().text_range(),
            ))
        })
        .collect()
}

fn current_severity(
    levels: &Levels,
    lint: &'static Lint<'static>,
    node: &SyntaxNode,
) -> Result<Option<Severity>, whippy_scopes::Error> {
    let scopes: Vec<_> = named_scope(node)
        .map(|scope| whippy_scopes::Scope::lower(scope.attrs()))
        .collect();
    let active = scopes
        .iter()
        .rev()
        .map(whippy_scopes::Scope::written)
        .collect::<Result<Vec<_>, _>>()?;
    let frames: Vec<_> = active.iter().collect();
    Ok(match whippy_scopes::record(levels, lint, &frames) {
        whippy_scopes::Decision::Set(Level::Warn) => Some(Severity::Warning),
        whippy_scopes::Decision::Set(Level::Deny | Level::Forbid) => Some(Severity::Error),
        whippy_scopes::Decision::Set(Level::Allow) | whippy_scopes::Decision::Expected => None,
    })
}

pub(crate) fn read(text: &str, edition: Edition, levels: &Levels) -> Result<PrintFacts, Error> {
    let parsed = SourceFile::parse(text, edition);
    let file = parsed.tree();
    let root = file.syntax();
    let mut facts = PrintFacts::default();
    let mut errors = parsed.errors().into_iter();
    if let Some(first) = errors.next() {
        return Err(whippy_source::SourceError::Parse {
            first,
            remaining: errors.collect(),
            text: text.to_owned(),
        }
        .into());
    }
    let shadows = shadows(root);
    let uncertain_imports = root.descendants().filter_map(ast::Use::cast).any(|import| {
        let Some(tree) = import.use_tree() else {
            return true;
        };
        tree.syntax()
            .descendants_with_tokens()
            .filter_map(ra_ap_syntax::NodeOrToken::into_token)
            .any(|token| stream(token.text()).is_some() || matches!(token.text(), "*" | "std"))
    });
    for call in root.descendants().filter_map(ast::MacroCall::cast) {
        let Some(path) = call.path() else {
            continue;
        };
        let Some(name) = path.segment().and_then(|segment| segment.name_ref()) else {
            continue;
        };
        let spelling = name.text();
        let Some((stream, message)) = stream(spelling) else {
            continue;
        };
        let node = call.syntax();
        let range = node.text_range();
        if uncertain_imports || uncertain_attributes(node) {
            facts.incomplete = true;
            continue;
        }
        if let Some(parent) = path.qualifier() {
            if parent.syntax().text() != "std" && parent.syntax().text() != "::std" {
                continue;
            }
        } else if shadows.iter().any(|(name, scope, definition)| {
            spelling == name && scope.contains_range(range) && definition.end() <= range.start()
        }) {
            continue;
        }
        let Some(owner) = owner(node) else {
            facts.incomplete = true;
            continue;
        };
        let Some(severity) = current_severity(levels, stream.lint(), node)? else {
            continue;
        };
        facts
            .groups
            .entry((stream, owner))
            .or_default()
            .push(Emission {
                severity,
                position: Position::at(text, range.start().into()),
                message,
            });
    }
    Ok(facts)
}
