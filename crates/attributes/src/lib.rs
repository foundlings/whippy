use ra_ap_cfg::{CfgAtom, CfgOptions, CfgExpr};
use ra_ap_syntax::{AstNode, TextRange, ast};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AttributeError {
    #[error("unsupported or malformed conditional attribute at {range:?}")]
    Predicate { range: TextRange },
}

#[derive(Debug, PartialEq, Eq)]
pub enum Selection<'a, T> {
    Inactive,
    Active(Vec<&'a T>),
}

pub struct Attributes<T>(Vec<Entry<T>>);

enum Entry<T> {
    Require(Predicate),
    When(Predicate, Attributes<T>),
    Payload(T),
}

struct Predicate {
    expr: CfgExpr,
    atoms: Vec<TextRange>,
    range: TextRange,
}

impl Predicate {
    fn new(predicate: Option<ast::CfgPredicate>, range: TextRange) -> Self {
        let atoms = predicate
            .iter()
            .flat_map(|pred| pred.syntax().descendants())
            .filter_map(ast::CfgAtom::cast)
            .map(|atom| atom.syntax().text_range())
            .collect();
        Self {
            atoms,
            expr: predicate.map_or(CfgExpr::Invalid, CfgExpr::parse_from_ast),
            range,
        }
    }

    fn evaluate(
        &self,
        options: &CfgOptions,
        visit: &mut impl FnMut(&str, Option<&str>, TextRange),
    ) -> Result<bool, AttributeError> {
        let mut ranges = self.atoms.iter().copied();
        observe(&self.expr, &mut ranges, visit)
            .filter(|()| ranges.next().is_none())
            .ok_or(AttributeError::Predicate { range: self.range })?;
        options
            .check(&self.expr)
            .ok_or(AttributeError::Predicate { range: self.range })
    }
}

/// The syntax tree and lowered expression enumerate atoms in source order.
/// Use the interned spelling and decoded value without storing another copy.
fn observe(
    expr: &CfgExpr,
    ranges: &mut impl Iterator<Item = TextRange>,
    visit: &mut impl FnMut(&str, Option<&str>, TextRange),
) -> Option<()> {
    match expr {
        CfgExpr::Atom(CfgAtom::Flag(name)) => {
            let at = ranges.next()?;
            if !matches!(name.as_str(), "true" | "false") {
                visit(name.as_str(), None, at);
            }
        },
        CfgExpr::Atom(CfgAtom::KeyValue { key, value }) => {
            visit(key.as_str(), Some(value.as_str()), ranges.next()?);
        },
        CfgExpr::All(exprs) | CfgExpr::Any(exprs) => {
            for child in exprs {
                observe(child, ranges, visit)?;
            }
        },
        CfgExpr::Not(child) => observe(child, ranges, visit)?,
        CfgExpr::Invalid => return None,
    }
    Some(())
}

impl<T> Attributes<T> {
    /// Pass attributes from a validated syntax tree in source order.
    pub fn lower(
        attrs: impl Iterator<Item = ast::Attr>,
        extract: impl Fn(ast::Meta) -> Option<T>,
    ) -> Self {
        Self::from_metas(attrs.filter_map(|attr| attr.meta()), &extract)
    }

    fn from_metas(
        metas: impl Iterator<Item = ast::Meta>,
        extract: &impl Fn(ast::Meta) -> Option<T>,
    ) -> Self {
        Self(
            metas
                .filter_map(|meta| {
                    let range = meta.syntax().text_range();
                    match meta {
                        ast::Meta::CfgMeta(cfg) => {
                            Some(Entry::Require(Predicate::new(cfg.cfg_predicate(), range)))
                        },
                        ast::Meta::CfgAttrMeta(group) => Some(Entry::When(
                            Predicate::new(group.cfg_predicate(), range),
                            Self::from_metas(group.metas(), extract),
                        )),
                        payload @ (ast::Meta::KeyValueMeta(_)
                        | ast::Meta::PathMeta(_)
                        | ast::Meta::TokenTreeMeta(_)
                        | ast::Meta::UnsafeMeta(_)) => extract(payload).map(Entry::Payload),
                    }
                })
                .collect(),
        )
    }

    /// Payloads written directly on this scope, before cfg expansion.
    pub fn written(&self) -> impl Iterator<Item = &T> {
        self.0.iter().filter_map(|entry| match entry {
            Entry::Payload(value) => Some(value),
            Entry::Require(_) | Entry::When(..) => None,
        })
    }

    pub fn select(&self, options: &CfgOptions) -> Result<Selection<'_, T>, AttributeError> {
        self.select_observing(options, &mut |_, _, _| {})
    }

    /// Observe names and optional values in each predicate reached before an item is excluded.
    pub fn select_observing(
        &self,
        options: &CfgOptions,
        visit: &mut impl FnMut(&str, Option<&str>, TextRange),
    ) -> Result<Selection<'_, T>, AttributeError> {
        self.select_applying(options, visit, &mut |_| {})
    }

    /// Observe cfg_attr groups whose predicate succeeded.
    pub fn select_applying(
        &self,
        options: &CfgOptions,
        visit: &mut impl FnMut(&str, Option<&str>, TextRange),
        applied: &mut impl FnMut(TextRange),
    ) -> Result<Selection<'_, T>, AttributeError> {
        let mut selected = Vec::new();
        for entry in &self.0 {
            match entry {
                Entry::Require(predicate) => {
                    if !predicate.evaluate(options, visit)? {
                        return Ok(Selection::Inactive);
                    }
                },
                Entry::When(predicate, group) => {
                    if predicate.evaluate(options, visit)? {
                        applied(predicate.range);
                        match group.select_applying(options, visit, applied)? {
                            Selection::Inactive => return Ok(Selection::Inactive),
                            Selection::Active(values) => selected.extend(values),
                        }
                    }
                },
                Entry::Payload(value) => selected.push(value),
            }
        }
        Ok(Selection::Active(selected))
    }
}

#[cfg(test)]
#[path = "tests/conditions.rs"]
mod tests;
