//! Documentation candidates and the evidence specific to their owners.
use std::collections::BTreeMap;

use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, TextRange, TextSize,
    ast::{self, HasAttrs, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Span, Want};
use whippy_scopes::Decision;
use whippy_syntax_rules::{
    doc_contract::{self, Headings, Safety, SafetyContract, Subject},
    documentation::Document,
    doc_markup::Markup,
    missing_errors_doc, missing_panics_doc, missing_safety_doc, unnecessary_safety_doc,
};

use crate::source_policy::Active;

#[derive(Default)]
pub(crate) struct Contracts {
    functions: BTreeMap<TextSize, Function>,
}

struct Function {
    owner: TextRange,
    primary: TextRange,
    export: Ask,
    root_main: bool,
    safety: Option<Candidate>,
    errors: Option<missing_errors_doc::Return>,
    panics: PanicSection,
}

enum PanicSection {
    Covered,
    Missing(Vec<missing_panics_doc::Trigger>),
}

impl Contracts {
    pub(crate) fn observe_source(&mut self, node: &SyntaxNode, candidates: &mut Vec<Candidate>) {
        self.observe_trigger(node);
        if let Some(doc) = ast::DocComment::cast(node.clone()) {
            whippy_syntax_rules::tabs_in_doc_comments::check(&doc, candidates);
        }
    }

    pub(crate) fn observe_owner(
        &mut self,
        node: &SyntaxNode,
        docs: Option<(&Document, &Markup<'_>)>,
        candidates: &mut Vec<Candidate>,
    ) {
        if let Some(suspicious) = whippy_syntax_rules::suspicious_doc_comments::check(node) {
            candidates.push(suspicious);
            return;
        }
        if !matches!(
            node.kind(),
            SyntaxKind::FN | SyntaxKind::TRAIT | SyntaxKind::RECORD_FIELD | SyntaxKind::TUPLE_FIELD
        ) {
            return;
        }
        if doc_contract::has_conditional_docs(node) {
            return;
        }
        let headings = match docs {
            Some((document, markup)) => Headings::lower(document, markup),
            None if Document::written(node).is_some() => Headings::default(),
            None => return,
        };
        if let Some(function) = ast::Fn::cast(node.clone()) {
            if let Some(site) = Function::lower(node, &function, &headings) {
                self.functions.insert(node.text_range().start(), site);
            }
        } else if let Some(item) = ast::Trait::cast(node.clone()) {
            let safety = if item.unsafe_token().is_some() {
                Safety::Unsafe
            } else {
                Safety::Safe
            };
            if let Some(site) = SafetyContract::new(node, &headings, Subject::Trait(safety)) {
                candidates.extend(safety_candidate(site));
            }
        } else if let Some(site) = field(node, &headings) {
            candidates.extend(safety_candidate(site));
        }
    }

    fn observe_trigger(&mut self, node: &SyntaxNode) {
        let Some(trigger) = missing_panics_doc::Trigger::lower(node) else {
            return;
        };
        for ancestor in node.ancestors().skip(1) {
            if ancestor.kind() == SyntaxKind::FN {
                if let Some(function) = self.functions.get_mut(&ancestor.text_range().start())
                    && let PanicSection::Missing(triggers) = &mut function.panics
                {
                    triggers.push(trigger);
                }
                return;
            }
            if matches!(ancestor.kind(), SyntaxKind::CONST | SyntaxKind::STATIC)
                || ast::BlockExpr::cast(ancestor).is_some_and(|block| block.const_token().is_some())
            {
                return;
            }
        }
    }

    pub(crate) fn asks(&self, active: &Active<'_>, every: bool, asks: &mut Vec<Ask>) {
        for function in self.functions.values() {
            if !function.reached(active) {
                continue;
            }
            let mut needed = function
                .safety
                .as_ref()
                .is_some_and(|safety| every || active.enabled(safety.range, safety.lint));
            if let Some(errors) = &function.errors
                && (every || active.enabled(function.primary, &missing_errors_doc::LINT))
            {
                asks.push(errors.question());
                needed = true;
            }
            if let PanicSection::Missing(triggers) = &function.panics
                && (every || active.enabled(function.primary, &missing_panics_doc::LINT))
            {
                for trigger in triggers {
                    if active.includes(trigger.range()) {
                        asks.push(trigger.question());
                        needed = true;
                    }
                }
            }
            if needed {
                asks.push(function.export);
            }
        }
    }

    pub(crate) fn seeks_macros(&self, active: &Active<'_>, every: bool) -> bool {
        self.functions.values().any(|function| {
            function.reached(active)
                && (every || active.enabled(function.primary, &missing_panics_doc::LINT))
                && matches!(&function.panics, PanicSection::Missing(triggers)
                    if triggers.iter().any(|trigger| matches!(trigger, missing_panics_doc::Trigger::Macro(_))))
        })
    }

    pub(crate) fn candidates(
        &self,
        active: &Active<'_>,
        facts: &Facts,
        output: &mut Vec<Candidate>,
    ) {
        for function in self.functions.values() {
            let export = function.export;
            if !function.reached(active) || !facts.holds(export.span, export.want) {
                continue;
            }
            if let Some(safety) = &function.safety {
                output.push(Candidate { ..*safety });
            }
            if let Some(errors) = &function.errors {
                output.extend(errors.check(facts));
            }
            if let PanicSection::Missing(triggers) = &function.panics
                && active.enabled(function.primary, &missing_panics_doc::LINT)
            {
                let mut should_report = false;
                for trigger in triggers {
                    if !active.includes(trigger.range()) || !trigger.proved(facts) {
                        continue;
                    }
                    // Observe every matching expression to fulfill nested lint expectations.
                    let level = active.context.record(
                        trigger.range(),
                        &active.package.levels,
                        &missing_panics_doc::LINT,
                    );
                    should_report |= matches!(level, Decision::Set(level) if level != whippy_levels::Level::Allow);
                }
                if should_report {
                    output.push(missing_panics_doc::candidate(function.primary));
                }
            }
        }
    }
}

impl Function {
    fn lower(node: &SyntaxNode, function: &ast::Fn, headings: &Headings) -> Option<Self> {
        let list = node.parent()?;
        let owner = list.parent();
        let eligible = if list.kind() == SyntaxKind::ASSOC_ITEM_LIST {
            let owner = owner?;
            ast::Trait::can_cast(owner.kind())
                || ast::Impl::cast(owner).is_some_and(|implementation| {
                    implementation.trait_().is_none() && public(function)
                })
        } else {
            matches!(list.kind(), SyntaxKind::SOURCE_FILE | SyntaxKind::ITEM_LIST)
                && public(function)
        };
        if !eligible
            || node
                .ancestors()
                .skip(1)
                .any(|parent| doc_contract::has_hidden_docs(&parent))
        {
            return None;
        }
        let safety = if function.unsafe_token().is_some() {
            Safety::Unsafe
        } else {
            Safety::Safe
        };
        let contract = SafetyContract::new(node, headings, Subject::Function(safety))?;
        let name = function.name()?;
        let span = name.syntax().text_range();
        Some(Self {
            owner: node.text_range(),
            primary: contract.range,
            export: Ask {
                span: Span {
                    start: span.start().into(),
                    end: span.end().into(),
                },
                want: Want::ExportedFunction,
            },
            root_main: list.kind() == SyntaxKind::SOURCE_FILE && name.text() == "main",
            safety: safety_candidate(contract),
            errors: (!headings.errors)
                .then(|| missing_errors_doc::Return::lower(function, contract.range))
                .flatten(),
            panics: if headings.panics
                || list
                    .parent()
                    .is_some_and(|owner| ast::Trait::can_cast(owner.kind()))
            {
                PanicSection::Covered
            } else {
                PanicSection::Missing(Vec::new())
            },
        })
    }

    fn reached(&self, active: &Active<'_>) -> bool {
        let target = active.visit.target.target;
        let entry = self.root_main
            && matches!(active.source.origin, whippy_modules::Origin::Root)
            && (target.is_bin() || target.is_example() || target.is_custom_build());
        !entry
            && active.includes(self.primary)
            && !active.source.facts.opaque.iter().any(|(attr, _)| {
                self.owner.contains_range(*attr) && attr.start() < self.primary.start()
            })
    }
}

fn public(item: &impl HasVisibility) -> bool {
    item.visibility()
        .is_some_and(|visibility| matches!(visibility.kind(), ast::VisibilityKind::Pub))
}

fn safety_candidate(site: SafetyContract) -> Option<Candidate> {
    missing_safety_doc::check(site).or_else(|| unnecessary_safety_doc::check(site))
}

fn field(node: &SyntaxNode, headings: &Headings) -> Option<SafetyContract> {
    if ast::RecordField::cast(node.clone()).is_some_and(|field| field.unsafe_token().is_some()) {
        SafetyContract::new(node, headings, Subject::Field(Safety::Unsafe))
    } else if headings.safety
        && let Some(root) = ast::SourceFile::cast(node.ancestors().last()?)
        && root.attrs().any(|attr| {
            attr.simple_name().as_deref() == Some("feature")
                && matches!(attr.meta(), Some(ast::Meta::TokenTreeMeta(meta))
                    if meta.token_tree().is_some_and(|tree| tree.syntax().children_with_tokens()
                        .any(|element| element.as_token().is_some_and(|token| token.text() == "unsafe_fields"))))
        })
    {
        SafetyContract::new(node, headings, Subject::Field(Safety::Safe))
    } else {
        None
    }
}
