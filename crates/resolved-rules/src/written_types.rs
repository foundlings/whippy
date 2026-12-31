//! Shared source shapes for checks on directly written standard types.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasGenericArgs, HasVisibility},
};
use whippy_evidence::{Ask, Facts, Want};

#[derive(Clone, Copy)]
pub enum Standard {
    Option,
    Box,
    Vec,
    LinkedList,
    Collection,
    PointerWrapper,
    RefCounted,
    Buffer,
    Result,
    KeyCollection,
    InteriorMutable,
    MaybeUninit,
}

impl Standard {
    fn names(self) -> &'static [&'static str] {
        match self {
            Self::Option => &["Option"],
            Self::Box => &["Box"],
            Self::Vec => &["Vec"],
            Self::LinkedList => &["LinkedList"],
            Self::Collection => &[
                "Vec",
                "String",
                "LinkedList",
                "VecDeque",
                "BinaryHeap",
                "BTreeMap",
                "BTreeSet",
                "HashMap",
                "HashSet",
            ],
            Self::PointerWrapper => &["Box", "Rc", "Arc"],
            Self::RefCounted => &["Rc", "Arc"],
            Self::Buffer => &["String", "PathBuf", "OsString", "Vec"],
            Self::Result => &["Result"],
            Self::KeyCollection => &["HashMap", "BTreeMap", "HashSet", "BTreeSet"],
            Self::InteriorMutable => &[
                "Cell",
                "RefCell",
                "UnsafeCell",
                "AtomicBool",
                "AtomicU8",
                "AtomicU16",
                "AtomicU32",
                "AtomicU64",
                "AtomicUsize",
                "AtomicI8",
                "AtomicI16",
                "AtomicI32",
                "AtomicI64",
                "AtomicIsize",
            ],
            Self::MaybeUninit => &["MaybeUninit"],
        }
    }

    fn matches(self, path: &str) -> bool {
        let path = path
            .strip_prefix("std::")
            .or_else(|| path.strip_prefix("core::"))
            .or_else(|| path.strip_prefix("alloc::"))
            .unwrap_or(path);
        match self {
            Self::Option => path == "option::Option",
            Self::Box => path == "boxed::Box",
            Self::Vec => path == "vec::Vec",
            Self::LinkedList => path == "collections::linked_list::LinkedList",
            Self::Collection => {
                matches!(path, "vec::Vec" | "string::String")
                    || path.strip_prefix("collections::").is_some_and(|path| {
                        path.rsplit("::").next().is_some_and(|name| {
                            name != "Vec" && name != "String" && self.names().contains(&name)
                        })
                    })
            },
            Self::PointerWrapper => {
                matches!(path, "boxed::Box" | "rc::Rc" | "sync::Arc")
            },
            Self::RefCounted => matches!(path, "rc::Rc" | "sync::Arc"),
            Self::Buffer => matches!(
                path,
                "string::String"
                    | "path::PathBuf"
                    | "ffi::OsString"
                    | "ffi::os_str::OsString"
                    | "vec::Vec"
            ),
            Self::Result => path == "result::Result",
            Self::KeyCollection => {
                path.starts_with("collections::")
                    && self.names().iter().any(|name| path.ends_with(name))
            },
            Self::InteriorMutable => {
                let name = path.rsplit("::").next();
                let cell = path.starts_with("cell::")
                    && name.is_some_and(|name| matches!(name, "Cell" | "RefCell" | "UnsafeCell"));
                let atomic = path.contains("atomic::")
                    && name.is_some_and(|name| self.names().contains(&name));
                cell || atomic
            },
            Self::MaybeUninit => {
                matches!(path, "mem::maybe_uninit::MaybeUninit" | "mem::MaybeUninit")
            },
        }
    }
}

pub struct Path {
    range: TextRange,
    name: String,
    standard: Standard,
}

impl Path {
    #[must_use]
    pub fn lower(ty: &ast::Type, standard: Standard) -> Option<Self> {
        let ast::Type::PathType(ty) = unparen(ty.clone())? else {
            return None;
        };
        Self::lower_path(&ty.path()?, standard)
    }

    #[must_use]
    pub fn lower_path(path: &ast::Path, standard: Standard) -> Option<Self> {
        Some(Self {
            range: path.syntax().text_range(),
            name: path.segment()?.name_ref()?.text().to_string(),
            standard,
        })
    }

    #[must_use]
    pub fn may_match(&self, renames: &[(String, String)]) -> bool {
        self.standard.names().iter().any(|name| {
            self.name == *name
                || renames
                    .iter()
                    .any(|(old, new)| old == name && new == &self.name)
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        crate::ask(self.range, Want::BuiltinTypePath)
    }

    #[must_use]
    pub fn resolves(&self, facts: &Facts) -> bool {
        facts
            .listed_for(self.question())
            .is_some_and(|path| self.standard.matches(path))
    }

    #[must_use]
    pub fn collection(&self, facts: &Facts) -> Option<&'static str> {
        let path = facts.listed_for(self.question())?;
        self.standard.matches(path).then_some(())?;
        let name = path.rsplit("::").next()?;
        self.standard
            .names()
            .iter()
            .copied()
            .find(|item| *item == name)
    }
}

#[must_use]
pub fn unparen(mut ty: ast::Type) -> Option<ast::Type> {
    while let ast::Type::ParenType(parentheses) = ty {
        ty = parentheses.ty()?;
    }
    Some(ty)
}

/// A single written type argument, with no explicit allocator or other argument.
#[must_use]
pub fn only_argument(ty: &ast::Type) -> Option<ast::Type> {
    let ast::Type::PathType(path) = unparen(ty.clone())? else {
        return None;
    };
    let list = path.path()?.segment()?.generic_arg_list()?;
    let mut arguments = list.generic_args();
    let ast::GenericArg::TypeArg(first) = arguments.next()? else {
        return None;
    };
    if arguments.next().is_some() {
        return None;
    }
    unparen(first.ty()?)
}

#[must_use]
pub fn shared_reference(ty: &ast::Type) -> Option<ast::Type> {
    let ast::Type::RefType(reference) = unparen(ty.clone())? else {
        return None;
    };
    if reference.mut_token().is_some() {
        return None;
    }
    unparen(reference.ty()?)
}

/// A type site's nearest non-type owner.
#[must_use]
pub fn owner(node: &SyntaxNode) -> Option<SyntaxNode> {
    node.ancestors().skip(1).find(|parent| {
        !ast::Type::can_cast(parent.kind())
            && !ast::GenericArg::can_cast(parent.kind())
            && !ast::GenericArgList::can_cast(parent.kind())
            && !ast::Path::can_cast(parent.kind())
            && !ast::PathSegment::can_cast(parent.kind())
    })
}

fn trait_impl(node: &SyntaxNode) -> bool {
    node.ancestors()
        .find_map(ast::Impl::cast)
        .is_some_and(|item| item.trait_().is_some())
}

#[must_use]
pub fn signature_or_field(node: &SyntaxNode) -> bool {
    let Some(owner) = owner(node) else {
        return false;
    };
    if ast::Param::can_cast(owner.kind()) {
        return owner
            .parent()
            .and_then(|list| list.parent())
            .is_some_and(|parent| ast::Fn::can_cast(parent.kind()) && !trait_impl(&parent));
    }
    if ast::RetType::can_cast(owner.kind()) || ast::Const::can_cast(owner.kind()) {
        return !trait_impl(&owner);
    }
    ast::Static::can_cast(owner.kind())
        || ast::TupleField::can_cast(owner.kind())
        || ast::RecordField::can_cast(owner.kind())
}

#[must_use]
pub fn direct_collection_position(node: &SyntaxNode, associated_alias: bool) -> bool {
    if node
        .ancestors()
        .skip(1)
        .take_while(|parent| {
            ast::Type::can_cast(parent.kind())
                || ast::GenericArg::can_cast(parent.kind())
                || ast::GenericArgList::can_cast(parent.kind())
                || ast::Path::can_cast(parent.kind())
                || ast::PathSegment::can_cast(parent.kind())
        })
        .last()
        .is_some_and(|parent| ast::TupleType::can_cast(parent.kind()))
    {
        return false;
    }
    signature_or_field(node)
        || (associated_alias
            && owner(node).is_some_and(|owner| {
                ast::TypeAlias::can_cast(owner.kind())
                    && owner
                        .ancestors()
                        .any(|parent| ast::Trait::can_cast(parent.kind()))
            }))
}

fn public(item: &impl HasVisibility) -> bool {
    item.visibility()
        .is_some_and(|visibility| matches!(visibility.kind(), ast::VisibilityKind::Pub))
}

pub fn exported(node: &SyntaxNode) -> bool {
    let Some(owner) = owner(node) else {
        return false;
    };
    let enclosing_public = owner
        .ancestors()
        .filter_map(ast::Module::cast)
        .all(|module| public(&module));
    if !enclosing_public {
        return false;
    }
    for ancestor in owner.ancestors() {
        if let Some(function) = ast::Fn::cast(ancestor.clone()) {
            return public(&function)
                || ancestor
                    .ancestors()
                    .find_map(ast::Trait::cast)
                    .is_some_and(|item| public(&item));
        }
        if let Some(item) = ast::Const::cast(ancestor.clone()) {
            return public(&item)
                || ancestor
                    .ancestors()
                    .find_map(ast::Trait::cast)
                    .is_some_and(|item| public(&item));
        }
        if let Some(item) = ast::Static::cast(ancestor.clone()) {
            return public(&item);
        }
        if let Some(item) = ast::TypeAlias::cast(ancestor.clone()) {
            return public(&item)
                || ancestor
                    .ancestors()
                    .find_map(ast::Trait::cast)
                    .is_some_and(|item| public(&item));
        }
        if let Some(field) = ast::RecordField::cast(ancestor.clone())
            && !public(&field)
            && !ancestor
                .ancestors()
                .any(|parent| ast::Variant::can_cast(parent.kind()))
        {
            return false;
        }
        if let Some(field) = ast::TupleField::cast(ancestor.clone())
            && !public(&field)
            && !ancestor
                .ancestors()
                .any(|parent| ast::Variant::can_cast(parent.kind()))
        {
            return false;
        }
        if let Some(item) = ast::Struct::cast(ancestor.clone()) {
            return public(&item);
        }
        if let Some(item) = ast::Union::cast(ancestor.clone()) {
            return public(&item);
        }
        if let Some(item) = ast::Enum::cast(ancestor) {
            return public(&item);
        }
    }
    false
}

/// The type visitor does not recurse after it recognizes a reportable shape.
/// This includes shapes whose diagnostic is disabled by a lint level.
pub fn outermost(
    sites: impl Iterator<Item = whippy_candidate::Candidate>,
) -> Vec<whippy_candidate::Candidate> {
    use std::cmp::Reverse;
    let mut ordered: Vec<_> = sites.collect();
    ordered.sort_by_key(|site| (site.range.start(), Reverse(site.range.end())));
    let mut retained: Vec<whippy_candidate::Candidate> = Vec::with_capacity(ordered.len());
    for site in ordered {
        if retained
            .last()
            .is_none_or(|outer| !outer.range.contains_range(site.range))
        {
            retained.push(site);
        }
    }
    retained
}
