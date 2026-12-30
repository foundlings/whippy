use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::min_ident_chars",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    name: Box<str>,
    origin: Origin,
}

enum Origin {
    Declaration,
    Binding(TextRange),
    TraitName,
    TraitParameter(TextRange),
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        use SyntaxKind as Kind;
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "Only written declarations and bindings introduce names here"
        )]
        let (name, origin) = match node.kind() {
            Kind::IDENT_PAT => {
                let pattern = ast::IdentPat::cast(node.clone())?;
                let origin = if trait_parameter(node) {
                    if !node
                        .parent()
                        .is_some_and(|parent| ast::Param::can_cast(parent.kind()))
                    {
                        return None;
                    }
                    Origin::TraitParameter(node.text_range())
                } else {
                    Origin::Binding(node.text_range())
                };
                (pattern.name()?, origin)
            },
            Kind::USE_TREE => (
                ast::UseTree::cast(node.clone())?.rename()?.name()?,
                Origin::Declaration,
            ),
            Kind::FN
            | Kind::CONST
            | Kind::ENUM
            | Kind::MACRO_DEF
            | Kind::MACRO_RULES
            | Kind::MODULE
            | Kind::STATIC
            | Kind::STRUCT
            | Kind::TRAIT
            | Kind::TYPE_ALIAS
            | Kind::UNION
            | Kind::RECORD_FIELD
            | Kind::VARIANT => {
                if ast::Fn::cast(node.clone()).is_some_and(|function| {
                    externally_named(&function)
                        || node
                            .parent()
                            .is_some_and(|parent| ast::ExternItemList::can_cast(parent.kind()))
                }) {
                    return None;
                }
                (
                    ast::AnyHasName::cast(node.clone())?.name()?,
                    if trait_item(node) {
                        Origin::TraitName
                    } else {
                        Origin::Declaration
                    },
                )
            },
            _ => return None,
        };
        let spelling = name.text();
        let spelling = spelling.trim_start_matches("r#");
        (!spelling.starts_with('_')).then(|| Self {
            range: name.syntax().text_range(),
            name: spelling.into(),
            origin,
        })
    }

    #[must_use]
    pub fn eligible(&self, threshold: u64, allowed: &[String], lint_trait_impl: bool) -> bool {
        (lint_trait_impl || !matches!(self.origin, Origin::TraitName))
            && u64::try_from(self.name.chars().count()).is_ok_and(|count| count <= threshold)
            && !allowed.iter().any(|name| name == self.name.as_ref())
    }

    #[must_use]
    pub fn configured_message(&self, threshold: u64) -> Option<String> {
        let length = u64::try_from(self.name.chars().count()).ok()?;
        let missing = threshold.checked_sub(length)?.checked_add(1)?;
        let plural = if missing == 1 { "" } else { "s" };
        Some(format!(
            "this identifier is {missing} character{plural} too short"
        ))
    }

    #[must_use]
    pub fn question(&self, lint_trait_impl: bool) -> Option<Ask> {
        let (pattern, want) = match self.origin {
            Origin::Binding(pattern) => (pattern, Want::WrittenIdentifierBinding),
            Origin::TraitParameter(pattern) if !lint_trait_impl => {
                (pattern, Want::RenamedTraitParameter)
            },
            Origin::Declaration | Origin::TraitName | Origin::TraitParameter(_) => return None,
        };
        Some(Ask {
            span: Span {
                start: pattern.start().into(),
                end: pattern.end().into(),
            },
            want,
        })
    }

    #[must_use]
    pub fn check(&self, facts: &Facts, threshold: u64, lint_trait_impl: bool) -> Option<Candidate> {
        self.question(lint_trait_impl)
            .is_none_or(|ask| facts.holds(ask.span, ask.want))
            .then_some(Candidate {
                lint: &LINT,
                range: self.range,
                message: if threshold == 1 {
                    "this identifier consists of only a single character"
                } else {
                    "this identifier is shorter than the configured minimum"
                },
            })
    }
}

fn trait_item(node: &SyntaxNode) -> bool {
    node.parent()
        .filter(|parent| ast::AssocItemList::can_cast(parent.kind()))
        .and_then(|list| list.parent())
        .and_then(ast::Impl::cast)
        .is_some_and(|implementation| implementation.trait_().is_some())
}

fn trait_parameter(node: &SyntaxNode) -> bool {
    node.ancestors()
        .skip(1)
        .find(|parent| {
            ast::Param::can_cast(parent.kind())
                || ast::BlockExpr::can_cast(parent.kind())
                || ast::ClosureExpr::can_cast(parent.kind())
        })
        .filter(|parent| ast::Param::can_cast(parent.kind()))
        .and_then(|param| param.parent())
        .and_then(|list| list.parent())
        .is_some_and(|owner| ast::Fn::can_cast(owner.kind()) && trait_item(&owner))
}

fn externally_named(function: &ast::Fn) -> bool {
    function
        .attrs()
        .filter_map(|attribute| attribute.meta())
        .any(|meta| {
            let direct = if let ast::Meta::UnsafeMeta(wrapper) = meta {
                wrapper.meta()
            } else {
                Some(meta)
            };
            direct
                .and_then(|meta| meta.path())
                .and_then(|path| path.segment()?.name_ref())
                .is_some_and(|name| matches!(name.text(), "no_mangle" | "export_name"))
        })
}
