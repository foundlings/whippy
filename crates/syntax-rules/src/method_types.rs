//! Same-scope type declarations and inherent methods written in one file.

use std::collections::{HashMap, HashSet};
use ra_ap_syntax::{
    AstNode, SyntaxKind, SyntaxNode, TextRange, TextSize,
    ast::{self, HasAttrs, HasGenericParams, HasName, HasVisibility},
};
use crate::method_signature::{bare_name, exportable, scope};

#[derive(Default)]
pub struct WrittenTypes {
    declarations: HashMap<(TextSize, String), Declaration>,
    ambiguous_declarations: HashSet<(TextSize, String)>,
    implementations: HashMap<(TextSize, String), Vec<ast::Impl>>,
    shadows: HashSet<(TextSize, String)>,
    standard_imports: HashSet<(TextSize, String, String)>,
    local_traits: HashSet<(TextSize, String)>,
    traits: HashMap<(TextSize, String), ast::Trait>,
    aliases: HashMap<(TextSize, String), (String, bool)>,
    uncertain_preludes: HashSet<TextSize>,
    no_implicit_prelude: bool,
}

pub struct Declaration {
    pub range: TextRange,
    pub exported: bool,
    pub attributes: Vec<ast::Attr>,
    pub fields: Vec<ast::RecordField>,
    pub generic: bool,
    pub uninhabited: bool,
}

impl WrittenTypes {
    pub fn observe(&mut self, node: &SyntaxNode) {
        use ast::Item;
        if !matches!(
            node.kind(),
            SyntaxKind::STRUCT
                | SyntaxKind::ENUM
                | SyntaxKind::UNION
                | SyntaxKind::IMPL
                | SyntaxKind::TYPE_ALIAS
                | SyntaxKind::TRAIT
                | SyntaxKind::MODULE
                | SyntaxKind::USE
        ) {
            return;
        }
        let Some(item) = Item::cast(node.clone()) else {
            return;
        };
        let Some(owner) = scope(node) else {
            return;
        };
        #[expect(
            clippy::wildcard_enum_match_arm,
            reason = "only type namespace items affect method evidence"
        )]
        match item {
            Item::Struct(record) => {
                let fields = match record.field_list() {
                    Some(ast::FieldList::RecordFieldList(fields)) => fields.fields().collect(),
                    Some(ast::FieldList::TupleFieldList(_)) | None => Vec::new(),
                };
                self.declare(owner, &record, fields, false);
            },
            Item::Enum(enumeration) => {
                let empty = enumeration
                    .variant_list()
                    .is_some_and(|list| list.variants().next().is_none());
                self.declare(owner, &enumeration, Vec::new(), empty);
            },
            Item::Union(union) => {
                let fields = union
                    .record_field_list()
                    .into_iter()
                    .flat_map(|fields| fields.fields())
                    .collect();
                self.declare(owner, &union, fields, false);
            },
            Item::Impl(implementation) => {
                if let Some(name) = implementation.self_ty().as_ref().and_then(bare_name) {
                    self.implementations
                        .entry((owner, name))
                        .or_default()
                        .push(implementation);
                }
            },
            Item::TypeAlias(alias) => {
                self.shadow(owner, alias.name());
                if let (Some(name), Some(ty)) = (alias.name(), alias.ty())
                    && let Some(target) = bare_name(&ty)
                    && alias.generic_param_list().is_none()
                {
                    self.aliases.insert(
                        (owner, name.text().to_string()),
                        (target, exportable(&alias)),
                    );
                }
            },
            Item::Trait(trait_item) => {
                self.shadow(owner, trait_item.name());
                if let Some(name) = trait_item.name() {
                    self.local_traits.insert((owner, name.text().to_string()));
                    self.traits
                        .insert((owner, name.text().to_string()), trait_item);
                }
            },
            Item::Module(module) => self.shadow(owner, module.name()),
            Item::Use(import) => {
                if let Some(tree) = import.use_tree() {
                    self.import(owner, &tree);
                }
            },
            _ => {},
        }
    }

    pub fn observe_attribute(&mut self, attr: &ast::Attr) {
        if attr.simple_name().as_deref() == Some("no_implicit_prelude") {
            self.no_implicit_prelude = true;
        }
    }

    fn shadow(&mut self, owner: TextSize, name: Option<ast::Name>) {
        if let Some(name) = name {
            self.shadows.insert((owner, name.text().to_string()));
        }
    }

    fn declare(
        &mut self,
        owner: TextSize,
        item: &(impl HasAttrs + HasGenericParams + HasName + HasVisibility),
        fields: Vec<ast::RecordField>,
        uninhabited: bool,
    ) {
        let Some(name) = item.name().map(|name| name.text().to_string()) else {
            return;
        };
        let key = (owner, name);
        self.shadows.insert(key.clone());
        if self.declarations.contains_key(&key) {
            self.ambiguous_declarations.insert(key.clone());
        }
        self.declarations.insert(
            key,
            Declaration {
                range: item.syntax().text_range(),
                exported: exportable(item)
                    && !item
                        .syntax()
                        .ancestors()
                        .any(|ancestor| ast::BlockExpr::can_cast(ancestor.kind())),
                attributes: item.attrs().collect(),
                fields,
                generic: item.generic_param_list().is_some(),
                uninhabited,
            },
        );
    }

    fn import(&mut self, owner: TextSize, tree: &ast::UseTree) {
        if tree.star_token().is_some() {
            self.uncertain_preludes.insert(owner);
        } else if let Some(list) = tree.use_tree_list() {
            for item in list.use_trees() {
                self.import(owner, &item);
            }
        } else if let Some(rename) = tree.rename() {
            self.shadow(owner, rename.name());
        } else if let Some(path) = tree.path() {
            if let Some(name) = path.segment().and_then(|segment| segment.name_ref()) {
                self.shadows.insert((owner, name.text().to_string()));
                for module in ["ops", "convert"] {
                    if ["std", "core"].into_iter().any(|library| {
                        crate::spelling(tree.syntax(), &[library, "::", module, "::", name.text()])
                    }) {
                        self.standard_imports.insert((
                            owner,
                            name.text().to_string(),
                            module.to_owned(),
                        ));
                    }
                }
            }
        }
    }

    #[must_use]
    pub fn declaration(&self, node: &SyntaxNode, name: &str) -> Option<&Declaration> {
        self.declarations.get(&(scope(node)?, name.to_owned()))
    }

    #[must_use]
    pub fn unique_declaration(&self, node: &SyntaxNode, name: &str) -> Option<&Declaration> {
        let key = (scope(node)?, name.to_owned());
        if self.ambiguous_declarations.contains(&key) {
            return None;
        }
        self.declarations.get(&key)
    }

    #[must_use]
    pub fn implementations(&self, node: &SyntaxNode, name: &str) -> &[ast::Impl] {
        scope(node)
            .and_then(|owner| self.implementations.get(&(owner, name.to_owned())))
            .map_or(&[], Vec::as_slice)
    }

    #[must_use]
    pub fn shadows(&self, origin: &SyntaxNode, name: &str) -> bool {
        origin
            .ancestors()
            .filter_map(|node| scope(&node))
            .any(|owner| {
                self.uncertain_preludes.contains(&owner)
                    || self.shadows.contains(&(owner, name.to_owned()))
            })
    }

    #[must_use]
    pub fn local_trait(&self, origin: &SyntaxNode, name: &str) -> bool {
        scope(origin).is_some_and(|owner| self.local_traits.contains(&(owner, name.to_owned())))
    }

    #[must_use]
    pub fn standard_path(
        &self,
        origin: &SyntaxNode,
        path: &ast::Path,
        name: &str,
        module: &str,
    ) -> bool {
        if !path
            .segment()
            .and_then(|segment| segment.name_ref())
            .is_some_and(|found| found.text() == name)
        {
            return false;
        }
        let Some(parent) = path.qualifier() else {
            let imported = origin
                .ancestors()
                .filter_map(|node| scope(&node))
                .any(|owner| {
                    self.standard_imports
                        .contains(&(owner, name.to_owned(), module.to_owned()))
                });
            return imported || !self.no_implicit_prelude && !self.shadows(origin, name);
        };
        ["std", "core", "alloc"].into_iter().any(|library| {
            crate::spelling(parent.syntax(), &["::", library, "::", module])
                || crate::spelling(parent.syntax(), &[library, "::", module])
                    && !self.shadows(origin, library)
        })
    }

    #[must_use]
    pub fn trait_item(&self, origin: &SyntaxNode, name: &str) -> Option<ast::Trait> {
        self.traits.get(&(scope(origin)?, name.to_owned())).cloned()
    }

    #[must_use]
    pub fn alias_target(&self, origin: &SyntaxNode, name: &str) -> Option<&str> {
        let (target, exported) = self.aliases.get(&(scope(origin)?, name.to_owned()))?;
        (*exported).then_some(target.as_str())
    }
}

impl Declaration {
    #[must_use]
    pub fn derives(&self, name: &str) -> bool {
        self.attributes.iter().any(|attribute| {
            attribute.as_simple_call().is_some_and(|(called, tree)| {
                called == "derive"
                    && crate::attribute_arguments::split(&tree).any(|argument| {
                        argument.into_iter().any(|element| {
                            element
                                .into_token()
                                .is_some_and(|token| token.text() == name)
                        })
                    })
            })
        })
    }

    #[must_use]
    pub fn has_attribute(&self, name: &str) -> bool {
        self.attributes
            .iter()
            .any(|attr| attr.simple_name().as_deref() == Some(name))
    }
}
