//! Lower related method checks using the source walk's same-file declarations.

use ra_ap_syntax::{
    AstNode, SyntaxNode,
    ast::{self, HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_syntax_rules::{
    double_must_use,
    len_without_is_empty::{self, LengthMethod},
    method_signature::{bare_name, base_path, exportable},
    method_types::WrittenTypes,
    misnamed_getters, must_use_unit, new_ret_no_self, new_without_default, self_named_constructors,
    wrong_self_convention::{self, Context, Ownership},
};

#[derive(Default)]
pub(crate) struct Sites {
    pub by_value: Vec<wrong_self_convention::ByValue>,
    pub length_traits: Vec<(Candidate, String)>,
    pub lengths: Vec<LengthMethod>,
    pub constructors: Vec<new_without_default::Constructor>,
}

#[derive(Default)]
pub(crate) struct Checks {
    types: WrittenTypes,
    functions: Vec<ast::Fn>,
    traits: Vec<ast::Trait>,
}

impl Checks {
    pub(crate) fn observe(&mut self, node: &SyntaxNode) {
        self.types.observe(node);
        if ast::Fn::can_cast(node.kind()) {
            if let Some(function) = ast::Fn::cast(node.clone())
                && (function
                    .attrs()
                    .any(|attr| attr.simple_name().as_deref() == Some("must_use"))
                    || double_must_use::has_active_reasonless_must_use(&function)
                    || parent(node).is_some_and(|owner| {
                        ast::Impl::can_cast(owner.kind()) || ast::Trait::can_cast(owner.kind())
                    }))
            {
                self.functions.push(function);
            }
        } else if ast::Trait::can_cast(node.kind()) {
            self.traits.extend(ast::Trait::cast(node.clone()));
        } else if ast::Attr::can_cast(node.kind())
            && let Some(attr) = ast::Attr::cast(node.clone())
        {
            self.types.observe_attribute(&attr);
        }
    }

    pub(crate) fn finish(&self, candidates: &mut Vec<Candidate>) -> Sites {
        let mut sites = Sites::default();
        for definition in &self.traits {
            if let Some(candidate) = len_without_is_empty::check_trait(definition, &self.types)
                && let Some(name) = definition.name()
            {
                sites.length_traits.push((candidate, format!("trait `{}` has a `len` method but no (possibly inherited) `is_empty` method",name.text())));
            }
        }
        for function in &self.functions {
            candidates.extend(must_use_unit::check(function));
            let owner = parent(function.syntax());
            if let Some(implementation) = owner.clone().and_then(ast::Impl::cast) {
                let name = implementation.self_ty().as_ref().and_then(bare_name);
                candidates.extend(double_must_use::check(
                    function,
                    implementation.syntax(),
                    name.as_deref(),
                    &self.types,
                ));
                if implementation.trait_().is_none() {
                    self.inherent(
                        function,
                        &implementation,
                        name.as_deref(),
                        candidates,
                        &mut sites,
                    );
                }
            } else if let Some(trait_item) = owner.and_then(ast::Trait::cast) {
                candidates.extend(new_ret_no_self::check(
                    function,
                    trait_item.syntax(),
                    None,
                    &self.types,
                ));
                candidates.extend(double_must_use::check(
                    function,
                    trait_item.syntax(),
                    None,
                    &self.types,
                ));
                candidates.extend(wrong_self_convention::check(function, Context::Trait));
                sites.by_value.extend(wrong_self_convention::ByValue::lower(
                    function,
                    Context::Trait,
                ));
            } else {
                candidates.extend(double_must_use::check(
                    function,
                    function.syntax(),
                    None,
                    &self.types,
                ));
            }
        }
        sites
    }

    fn inherent(
        &self,
        function: &ast::Fn,
        implementation: &ast::Impl,
        name: Option<&str>,
        candidates: &mut Vec<Candidate>,
        sites: &mut Sites,
    ) {
        let node = implementation.syntax();
        let Some(name) = name else {
            return;
        };
        let declaration = self.types.declaration(node, name);
        let ownership = declaration
            .filter(|_| {
                function.name().is_some_and(|name| {
                    ["as_", "is_", "to_"]
                        .into_iter()
                        .any(|prefix| name.text().starts_with(prefix))
                })
            })
            .map_or(Ownership::Unknown, |declaration| {
                if declaration.derives("Copy") && !declaration.generic {
                    Ownership::Copy
                } else if self.types.implementations(node, name).iter().any(|other| {
                    other
                        .trait_()
                        .as_ref()
                        .and_then(base_path)
                        .is_some_and(|path| {
                            self.types
                                .standard_path(other.syntax(), &path, "Drop", "ops")
                        })
                }) {
                    Ownership::NonCopy
                } else {
                    Ownership::Unknown
                }
            });
        let exported =
            exportable(function) && declaration.is_none_or(|declaration| declaration.exported);
        let context = if exported {
            Context::Exported
        } else {
            Context::Inherent(ownership)
        };
        candidates.extend(wrong_self_convention::check(function, context));
        sites
            .by_value
            .extend(wrong_self_convention::ByValue::lower(function, context));
        sites.lengths.extend(len_without_is_empty::check(
            function,
            implementation,
            name,
            &self.types,
        ));
        if declaration.is_some() {
            candidates.extend(new_ret_no_self::check(
                function,
                node,
                Some(name),
                &self.types,
            ));
            candidates.extend(self_named_constructors::check(function, name));
            sites.constructors.extend(new_without_default::lower(
                function,
                implementation,
                name,
                &self.types,
            ));
            candidates.extend(misnamed_getters::check(
                function,
                implementation,
                name,
                &self.types,
            ));
        }
    }
}

fn parent(node: &SyntaxNode) -> Option<SyntaxNode> {
    ast::AssocItemList::cast(node.parent()?)?.syntax().parent()
}
