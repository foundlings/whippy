//! Resolves configured paths to definitions, so re-exports and aliases are followed.
use std::collections::HashMap;
use ra_ap_hir::{
    Adt, AsAssocItem, AssocItem, AssocItemContainer, Crate, Impl, Module, ModuleDef, ModuleSource,
    ScopeDef,
};
use ra_ap_syntax::{
    AstNode, ast,
    ast::{HasModuleItem, HasName},
};
use ra_ap_ide_db::RootDatabase;

/// The listed paths as one crate sees them.
pub struct Listed {
    definitions: Vec<(ModuleDef, String)>,
    /// Single names, which only a primitive type can be.
    primitives: Vec<String>,
    /// Two-segment paths can also name a primitive method without a crate prefix.
    primitive_methods: Vec<String>,
}

fn associated(db: &RootDatabase, adt: Adt, name: &str) -> Vec<ModuleDef> {
    Impl::all_for_type(db, adt.ty(db))
        .into_iter()
        .filter(|implementation| implementation.trait_(db).is_none())
        .flat_map(|implementation| implementation.items(db))
        .filter_map(|item| function_named(db, item, name))
        .collect()
}

fn function_named(db: &RootDatabase, item: AssocItem, name: &str) -> Option<ModuleDef> {
    match item {
        AssocItem::Function(function) if function.name(db).as_str() == name => {
            Some(ModuleDef::Function(function))
        },
        AssocItem::Function(_) | AssocItem::Const(_) | AssocItem::TypeAlias(_) => None,
    }
}

/// Whether the module brings this name in through a braced `use`.
fn grouped(db: &RootDatabase, module: Module, name: &str) -> bool {
    let imported = |items: &mut dyn Iterator<Item = ast::Item>| {
        items
            .filter_map(|item| ast::Use::cast(item.syntax().clone())?.use_tree())
            .flat_map(|tree| tree.syntax().descendants().filter_map(ast::UseTree::cast))
            .filter(|tree| {
                tree.syntax()
                    .parent()
                    .and_then(ast::UseTreeList::cast)
                    .is_some()
            })
            .any(|leaf| {
                let alias = leaf.rename().and_then(|rename| rename.name());
                alias.map_or_else(
                    || {
                        leaf.path()
                            .and_then(|path| path.segment())
                            .and_then(|segment| segment.name_ref())
                            .is_some_and(|last| last.text() == name)
                    },
                    |alias| alias.text() == name,
                )
            })
    };
    match module.definition_source(db).value {
        ModuleSource::SourceFile(file) => imported(&mut file.items()),
        ModuleSource::Module(inline) => inline
            .item_list()
            .is_some_and(|list| imported(&mut list.items())),
        ModuleSource::BlockExpr(_) => false,
    }
}

/// What one crate's paths name, shared by every crate that sees it the same way.
pub type Known = HashMap<(Crate, bool, String), Vec<ModuleDef>>;

/// Every definition the path names from `from`; none for a crate it does not see.
fn lookup(db: &RootDatabase, from: Crate, path: &str, known: &mut Known) -> Vec<ModuleDef> {
    let Some((first, rest)) = path.split_once("::") else {
        return Vec::new();
    };
    let krate = from
        .dependencies(db)
        .into_iter()
        .find(|dependency| dependency.name.as_str() == first)
        .map(|dependency| dependency.krate)
        .or_else(|| {
            from.display_name(db)
                .is_some_and(|own| own.crate_name().as_str() == first)
                .then_some(from)
        });
    let Some(krate) = krate else {
        return Vec::new();
    };
    known
        .entry((krate, krate == from, rest.to_owned()))
        .or_insert_with(|| within(db, krate, krate == from, rest))
        .clone()
}

pub(crate) fn within(db: &RootDatabase, krate: Crate, own: bool, path: &str) -> Vec<ModuleDef> {
    let mut found = vec![ModuleDef::Module(krate.root_module(db))];
    for segment in path.split("::") {
        found = found
            .into_iter()
            .flat_map(|outer| match outer {
                // Clippy does not follow braced re-exports inside the crate it checks.
                ModuleDef::Module(module) if own && grouped(db, module, segment) => Vec::new(),
                ModuleDef::Module(module) => module
                    .scope(db, None)
                    .into_iter()
                    .filter(|(name, _)| name.as_str() == segment)
                    .filter_map(|(_, item)| match item {
                        ScopeDef::ModuleDef(definition) => Some(definition),
                        ScopeDef::GenericParam(_)
                        | ScopeDef::ImplSelfType(_)
                        | ScopeDef::AdtSelfType(_)
                        | ScopeDef::Local(_)
                        | ScopeDef::Label(_)
                        | ScopeDef::Unknown => None,
                    })
                    .collect(),
                ModuleDef::Adt(adt) => associated(db, adt, segment),
                ModuleDef::Trait(owner) => owner
                    .items(db)
                    .into_iter()
                    .filter_map(|item| function_named(db, item, segment))
                    .collect(),
                ModuleDef::Function(_)
                | ModuleDef::EnumVariant(_)
                | ModuleDef::Const(_)
                | ModuleDef::Static(_)
                | ModuleDef::TypeAlias(_)
                | ModuleDef::BuiltinType(_)
                | ModuleDef::Macro(_) => Vec::new(),
            })
            .collect();
    }
    found
}

/// The trait's declaration of a function an implementation provides.
pub fn declared(db: &RootDatabase, definition: ModuleDef) -> Option<ModuleDef> {
    let ModuleDef::Function(function) = definition else {
        return None;
    };
    let AssocItemContainer::Impl(implementation) = function.as_assoc_item(db)?.container(db) else {
        return None;
    };
    let name = function.name(db);
    implementation
        .trait_(db)?
        .items(db)
        .into_iter()
        .find_map(|item| function_named(db, item, name.as_str()))
}

impl Listed {
    pub fn nothing() -> Self {
        Self {
            definitions: Vec::new(),
            primitives: Vec::new(),
            primitive_methods: Vec::new(),
        }
    }

    pub fn resolve<'a>(
        db: &RootDatabase,
        from: Crate,
        paths: impl Iterator<Item = &'a String>,
        known: &mut Known,
    ) -> Self {
        let mut listed = Self::nothing();
        for path in paths {
            if let Some((_, rest)) = path.split_once("::") {
                if !rest.contains("::") {
                    listed.primitive_methods.push(path.clone());
                }
                let found = lookup(db, from, path, known);
                listed.definitions.extend(
                    found
                        .into_iter()
                        .map(|definition| (definition, path.clone())),
                );
            } else {
                listed.primitives.push(path.clone());
            }
        }
        listed
    }

    pub fn path_of(&self, db: &RootDatabase, definition: ModuleDef) -> Option<&str> {
        if let ModuleDef::BuiltinType(builtin) = definition {
            let name = builtin.name();
            return self
                .primitives
                .iter()
                .find(|path| path.as_str() == name.as_str())
                .map(String::as_str);
        }
        if !self.primitive_methods.is_empty()
            && let ModuleDef::Function(function) = definition
            && let Some(item) = function.as_assoc_item(db)
            && let AssocItemContainer::Impl(owner) = item.container(db)
            && owner.module(db).krate(db).is_builtin(db)
            && owner.trait_(db).is_none()
        {
            let ty = owner.self_ty(db);
            let name = function.name(db);
            let builtin = ty.as_builtin().map(ra_ap_hir::BuiltinType::name);
            let prefix = if ty.as_slice().is_some() {
                Some("slice")
            } else {
                builtin.as_ref().map(ra_ap_hir::Name::as_str)
            };
            if let Some(prefix) = prefix {
                return self
                    .primitive_methods
                    .iter()
                    .find(|path| path.split_once("::") == Some((prefix, name.as_str())))
                    .map(String::as_str);
            }
        }
        let declaration = declared(db, definition);
        self.definitions
            .iter()
            .find(|(listed, _)| *listed == definition || Some(*listed) == declaration)
            .map(|(_, path)| path.as_str())
    }
}
