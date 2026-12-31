//! Which macro definitions can put a name a rule looks for into their expansion.
//!
//! Read from tokens and keyed by name, across all crates, so it only ever
//! over-approximates: two macros of one name count as one.
use std::collections::{BTreeSet, HashMap, HashSet, hash_map::Entry};
use ra_ap_parser::LexedStr;
use ra_ap_syntax::{Edition, SyntaxKind};

const UNWRAPS: [&str; 4] = ["unwrap", "expect", "unwrap_err", "expect_err"];

#[derive(Default)]
struct Definition {
    /// Spells a target, or builds a macro name from a fragment.
    reaches: bool,
    casts: bool,
    fields: bool,
    arithmetic: bool,
    calls: HashSet<String>,
}

pub struct Reach {
    names: BTreeSet<String>,
    defined: HashSet<String>,
    /// Why a name can reach: the name it calls or renames, or itself.
    interesting: HashMap<String, String>,
    /// Every name under which a target itself can be written.
    spellings: HashSet<String>,
    templates: HashSet<String>,
    literal_macros: BTreeSet<whippy_evidence::Span>,
}

#[derive(Clone, Copy)]
struct Token<'a> {
    kind: SyntaxKind,
    text: &'a str,
}

fn tokens(text: &str) -> Vec<Token<'_>> {
    let lexed = LexedStr::new(Edition::Edition2024, text);
    (0..lexed.len())
        .filter_map(|index| {
            Some(Token {
                kind: lexed.kind(index),
                text: text.get(lexed.text_range(index))?,
            })
        })
        .filter(|token| !token.kind.is_trivia())
        .collect()
}

fn opens(token: &Token<'_>) -> bool {
    matches!(token.text, "(" | "[" | "{")
}

/// The identifier an invocation at this `!` names, and whether a fragment builds it.
fn invoked<'a>(tokens: &[Token<'a>], bang: usize) -> Option<(&'a str, bool)> {
    if tokens.get(bang)?.text != "!" || !tokens.get(bang.checked_add(1)?).is_some_and(opens) {
        return None;
    }
    let before = tokens.get(bang.checked_sub(1)?)?;
    if before.kind == SyntaxKind::IDENT {
        let fragment = bang
            .checked_sub(2)
            .and_then(|index| tokens.get(index))
            .is_some_and(|token| token.text == "$");
        return Some((before.text, fragment));
    }
    // The end of a repetition or of a pasted name.
    matches!(before.text, ")" | "]" | "+" | "*").then_some(("", true))
}

/// The tokens of the delimited group starting here, and the index after it.
fn group<'t, 'a>(tokens: &'t [Token<'a>], start: usize) -> Option<(&'t [Token<'a>], usize)> {
    if !tokens.get(start).is_some_and(opens) {
        return None;
    }
    let mut depth = 0_usize;
    for (index, token) in tokens.iter().enumerate().skip(start) {
        if opens(token) {
            depth = depth.saturating_add(1);
        } else if matches!(token.text, ")" | "]" | "}") {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                let end = index.saturating_add(1);
                return Some((tokens.get(start..end)?, end));
            }
        }
    }
    None
}

fn record(definition: &mut Definition, body: &[Token<'_>], names: &BTreeSet<String>) {
    definition.fields |= body.windows(3).any(|window| {
        matches!(window, [key, colon, value] if key.kind == SyntaxKind::IDENT
            && colon.kind == SyntaxKind::COLON && value.kind == SyntaxKind::IDENT
            && key.text.trim_start_matches("r#") == value.text.trim_start_matches("r#"))
    });
    definition.arithmetic |= body
        .iter()
        .any(|token| matches!(token.text, "+" | "-" | "*" | "/" | "%"));
    for (index, token) in body.iter().enumerate() {
        if token.kind == SyntaxKind::IDENT && names.contains(token.text) {
            definition.reaches = true;
        }
        if token.kind == SyntaxKind::AS_KW {
            definition.casts = true;
        }
        if let Some((name, fragment)) = invoked(body, index) {
            if fragment {
                definition.reaches = true;
                definition.casts = true;
                definition.fields = true;
            } else {
                definition.calls.insert(name.to_owned());
            }
        }
    }
}

fn definitions(
    tokens: &[Token<'_>],
    names: &BTreeSet<String>,
    found: &mut HashMap<String, Definition>,
) {
    for (index, token) in tokens.iter().enumerate() {
        let at = |offset| tokens.get(index.saturating_add(offset));
        let (name, body) = if token.text == "macro_rules" && at(1).is_some_and(|t| t.text == "!") {
            // A name taken from a fragment is unknown, so its generator reaches.
            (at(2).map(|t| t.text), index.saturating_add(3))
        } else if token.kind == SyntaxKind::MACRO_KW {
            (at(1).map(|t| t.text), index.saturating_add(2))
        } else {
            continue;
        };
        let Some(name) = name else { continue };
        let Some((mut body_tokens, mut end)) = group(tokens, body) else {
            continue;
        };
        let definition = found.entry(name.to_owned()).or_default();
        record(definition, body_tokens, names);
        // `macro name(args) { body }` has a second group.
        if token.kind == SyntaxKind::MACRO_KW {
            while let Some(next) = group(tokens, end) {
                (body_tokens, end) = next;
                record(definition, body_tokens, names);
            }
        }
    }
}

/// The `a as c` pairs of import declarations.
fn renames<'a>(tokens: &[Token<'a>]) -> Vec<(&'a str, &'a str)> {
    let mut found = Vec::new();
    let mut importing = false;
    for (index, token) in tokens.iter().enumerate() {
        if token.kind == SyntaxKind::USE_KW {
            importing = true;
        } else if token.kind == SyntaxKind::SEMICOLON {
            importing = false;
        } else if token.kind == SyntaxKind::AS_KW && importing {
            let before = index.checked_sub(1).and_then(|at| tokens.get(at));
            let after = tokens.get(index.saturating_add(1));
            if let (Some(before), Some(after)) = (before, after) {
                found.push((before.text, after.text));
            }
        }
    }
    found
}

fn trace<'a>(
    callers: &HashMap<&str, Vec<&'a str>>,
    aliases: &HashMap<&str, Vec<&'a str>>,
    mut pending: Vec<(&'a str, &'a str)>,
) -> HashMap<String, String> {
    let mut interesting = HashMap::new();
    while let Some((name, cause)) = pending.pop() {
        if let Entry::Vacant(slot) = interesting.entry(name.to_owned()) {
            slot.insert(cause.to_owned());
            let users = callers.get(name).into_iter().chain(aliases.get(name));
            pending.extend(users.flatten().map(|user| (*user, name)));
        }
    }
    interesting
}

fn defines_macro(text: &str) -> bool {
    text.contains("macro_rules") || text.contains("macro ")
}

fn imports_alias(text: &str) -> bool {
    text.contains(" as ") && text.contains("use ")
}

/// These texts can affect expansion decisions even in disconnected crates.
pub(crate) fn contributes(text: &str) -> bool {
    defines_macro(text) || imports_alias(text)
}

impl Reach {
    /// `texts` must include every source that defines or renames a macro.
    pub fn build<'a>(
        targets: &whippy_evidence::Targets,
        texts: impl Iterator<Item = &'a str>,
    ) -> Self {
        let names = &targets.names;
        let invoked = &targets.invoked;
        let mut found = HashMap::new();
        let mut aliases = HashMap::<&str, Vec<&str>>::new();
        for text in texts {
            let defines = defines_macro(text);
            let imports = imports_alias(text);
            if !defines && !imports {
                continue;
            }
            let tokens = tokens(text);
            if imports {
                for (from, to) in renames(&tokens) {
                    aliases.entry(from).or_default().push(to);
                }
            }
            if defines {
                definitions(&tokens, names, &mut found);
            }
        }
        let mut callers = HashMap::<&str, Vec<&str>>::new();
        for (name, definition) in &found {
            for call in &definition.calls {
                callers.entry(call).or_default().push(name);
            }
        }
        let interesting = trace(
            &callers,
            &aliases,
            names
                .iter()
                .map(String::as_str)
                .chain(
                    found
                        .iter()
                        .filter(|(_, def)| def.reaches)
                        .map(|(name, _)| name.as_str()),
                )
                .map(|name| (name, name))
                .collect(),
        );
        let templates =
            if targets.template_casts || targets.template_fields || targets.template_arithmetic {
                trace(
                    &callers,
                    &aliases,
                    found
                        .iter()
                        .filter(|(_, def)| {
                            (targets.template_casts && def.casts)
                                || (targets.template_fields && def.fields)
                                || (targets.template_arithmetic && def.arithmetic)
                        })
                        .map(|(name, _)| (name.as_str(), name.as_str()))
                        .collect(),
                )
                .into_keys()
                .collect()
            } else {
                HashSet::new()
            };
        let mut spellings = HashSet::<String>::new();
        let mut renamed = names
            .iter()
            .chain(invoked)
            .map(String::as_str)
            .collect::<Vec<_>>();
        while let Some(name) = renamed.pop() {
            if spellings.insert(name.to_owned()) {
                renamed.extend(aliases.get(name).into_iter().flatten());
            }
        }
        Self {
            spellings,
            templates,
            names: names.clone(),
            defined: found.into_keys().collect(),
            interesting,
            literal_macros: targets.literal_macros.clone(),
        }
    }

    /// Exact source calls that a rule has asked to inspect as literal macros.
    pub fn literal_macro(&self, at: whippy_evidence::Span) -> bool {
        self.literal_macros.contains(&at)
    }

    /// Whether an invocation written with this name can be a target itself.
    pub fn spells_target(&self, name: &str) -> bool {
        self.spellings.contains(name)
    }

    /// The names that make this one reach a target, ending at its own cause.
    pub fn why<'a>(&'a self, mut name: &'a str) -> Vec<&'a str> {
        let mut chain = vec![name];
        while let Some(cause) = self.interesting.get(name) {
            if cause == name {
                break;
            }
            chain.push(cause);
            name = cause;
        }
        chain
    }

    /// A name with no visible definition might do anything.
    fn can_reach(&self, name: &str) -> bool {
        self.interesting.contains_key(name) || !self.defined.contains(name)
    }

    /// Only visible definitions can lead to evidence in a same-file template.
    pub fn reaches_template(&self, name: &str, arguments: &str) -> bool {
        if self.templates.contains(name) {
            return true;
        }
        if self.templates.is_empty() {
            return false;
        }
        let tokens = tokens(arguments);
        tokens.iter().enumerate().any(|(index, _)| {
            invoked(&tokens, index).is_some_and(|(name, _)| self.templates.contains(name))
        })
    }

    /// Whether expanding can matter: the caller wrote a target or an invocation
    /// that reaches one, or the invoked macro's own definition does.
    pub fn matters(&self, invoked_name: &str, arguments: &str, unwraps: bool) -> bool {
        let tokens = tokens(arguments);
        let written = tokens.iter().enumerate().any(|(index, token)| {
            (token.kind == SyntaxKind::IDENT
                && (self.names.contains(token.text) || (unwraps && UNWRAPS.contains(&token.text))))
                || invoked(&tokens, index).is_some_and(|(name, fragment)| {
                    fragment || (!self.names.is_empty() && self.can_reach(name))
                })
        });
        written || (!self.names.is_empty() && self.can_reach(invoked_name))
    }
}

#[cfg(test)]
#[path = "tests/reach.rs"]
mod tests;
