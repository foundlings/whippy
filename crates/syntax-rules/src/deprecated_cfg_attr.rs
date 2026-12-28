use crate::{
    msrv::{self, Msrv},
    spelling,
};
use ra_ap_syntax::{AstNode, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::deprecated_cfg_attr",
    groups: &["clippy::complexity", "clippy::default"],
    default: Level::Warn,
};

pub struct Site {
    range: ra_ap_syntax::TextRange,
    version: Msrv,
}

impl Site {
    #[must_use]
    pub fn lower(attr: &ast::Attr, meta: &ast::Meta) -> Option<Self> {
        let ast::Meta::CfgAttrMeta(group) = meta else {
            return None;
        };
        if attr.kind().is_inner() {
            return None;
        }
        let ast::CfgPredicate::CfgAtom(atom) = group.cfg_predicate()? else {
            return None;
        };
        if atom.ident_token()?.text() != "rustfmt" || atom.eq_token().is_some() {
            return None;
        }
        let mut payloads = group.metas();
        let path = payloads.next()?.as_simple_path()?;
        if payloads.next().is_some()
            || !(spelling(path.syntax(), &["rustfmt_skip"])
                || spelling(path.syntax(), &["rustfmt", "::", "skip"]))
        {
            return None;
        }
        let mut version = Msrv::Unspecified;
        for owner in attr
            .syntax()
            .ancestors()
            .skip(1)
            .filter_map(ast::AnyHasAttrs::cast)
        {
            match msrv::local(&owner)? {
                Msrv::Unspecified => {},
                explicit @ Msrv::Explicit(..) => {
                    version = explicit;
                    break;
                },
            }
        }
        Some(Self {
            range: attr.syntax().text_range(),
            version,
        })
    }

    #[must_use]
    pub fn check(
        &self,
        configured: Option<&str>,
        manifest: Option<(u64, u64)>,
    ) -> Option<Candidate> {
        let version = match self.version {
            Msrv::Explicit(major, minor) => Some((u64::from(major), u64::from(minor))),
            Msrv::Unspecified => match configured {
                Some(value) => {
                    let (major, minor) = msrv::parse(value)?;
                    Some((u64::from(major), u64::from(minor)))
                },
                None => manifest,
            },
        };
        version
            .is_none_or(|version| version >= (1, 30))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: "`cfg_attr` is deprecated for rustfmt and got replaced by tool attributes",
            })
    }
}

#[cfg(test)]
#[path = "tests/deprecated_cfg_attr.rs"]
mod tests;
