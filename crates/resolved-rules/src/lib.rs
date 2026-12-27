//! Lints decided by what a name resolves to.
use ra_ap_syntax::{
    AstNode, AstToken, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, HasArgList, HasAttrs, HasName, HasVisibility},
};
use whippy_clippy_config::settings::Restriction;
use whippy_evidence::{Ask, Span, Want};

pub mod cast_enum_truncation;
pub mod cast_lossless;
pub mod cast_possible_truncation;
pub mod cast_possible_wrap;
pub mod cast_precision_loss;
pub mod cast_sign_loss;
pub mod clone_on_copy;
pub mod redundant_closure;
pub mod needless_borrow;
pub mod default_numeric_fallback;
pub mod map_unwrap_or;
pub mod useless_conversion;
pub mod disallowed_methods;
pub mod disallowed_types;
pub mod dropping_copy_types;
pub mod eq_op;
pub mod indexing_slicing;
pub mod out_of_bounds_indexing;
pub mod integer_division;
pub mod string_slice;
pub mod large_enum_variant;
pub mod let_underscore_must_use;
pub mod match_same_arms;
pub mod mod_module_files;
pub mod self_named_module_files;
pub mod wildcard_enum_match_arm;
pub mod must_use_candidate;
pub mod needless_pass_by_value;

/// How a name is referred to, which decides where Clippy points.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// A method call, reported from the method name.
    Method,
    /// A path in an expression or a type.
    Path,
    /// A leaf of an import, reported on the whole declaration.
    Import,
}

/// A name a configuration might list.
pub struct Reference {
    pub kind: Kind,
    pub name: String,
    /// The segment before the name in a path.
    pub qualifier: Option<String>,
    /// What the worker resolves.
    pub asked: TextRange,
    /// What a report underlines.
    pub range: TextRange,
}

/// A node's range as the compiler sees it: without the comments and attributes
/// the parser attaches in front of it.
fn code_range(node: &SyntaxNode) -> TextRange {
    let start = node
        .children_with_tokens()
        .find(|element| {
            !element.kind().is_trivia()
                && element.kind() != SyntaxKind::ATTR
                && !ast::DocComment::can_cast(element.kind())
        })
        .map_or(node.text_range().start(), |element| {
            element.text_range().start()
        });
    TextRange::new(start, node.text_range().end())
}

pub(crate) fn ask(range: TextRange, want: Want) -> Ask {
    Ask {
        span: Span {
            start: range.start().into(),
            end: range.end().into(),
        },
        want,
    }
}

impl Reference {
    #[must_use]
    pub fn ask(&self) -> Ask {
        ask(self.asked, Want::Listed)
    }

    /// Method calls and paths, each path once for every prefix that names something.
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            let name = call.name_ref()?;
            return Some(Self {
                kind: Kind::Method,
                name: name.text().to_string(),
                qualifier: None,
                asked: node.text_range(),
                range: TextRange::new(name.syntax().text_range().start(), node.text_range().end()),
            });
        }
        let path = ast::Path::cast(node.clone())?;
        let name = path.segment()?.name_ref()?.text().to_string();
        let import = node.ancestors().find_map(ast::Use::cast);
        let (kind, range) = match import {
            None => (Kind::Path, node.text_range()),
            Some(import) => {
                // Only the path a leaf imports, not its prefixes.
                let tree = ast::UseTree::cast(node.parent()?)?;
                if tree.use_tree_list().is_some() || tree.star_token().is_some() {
                    return None;
                }
                (Kind::Import, code_range(import.syntax()))
            },
        };
        let qualifier = path
            .qualifier()
            .and_then(|qualifier| qualifier.segment())
            .and_then(|segment| segment.name_ref())
            .map(|name| name.text().to_string());
        Some(Self {
            kind,
            name,
            qualifier,
            asked: node.text_range(),
            range,
        })
    }
}

/// The names under which a listed path can be written in one file.
pub struct Spellings<'a> {
    /// Each listed name and, for an associated item, its type.
    listed: Vec<(Option<&'a str>, &'a str)>,
    renames: &'a [(String, String)],
}

impl<'a> Spellings<'a> {
    /// `renames` are the file's `use a as b` pairs.
    #[must_use]
    pub fn new(
        restrictions: impl Iterator<Item = &'a Restriction>,
        renames: &'a [(String, String)],
    ) -> Self {
        let listed = restrictions
            .filter_map(|restriction| {
                let mut segments = restriction.path.rsplit("::");
                let name = segments.next()?;
                let owner = segments
                    .next()
                    .filter(|owner| owner.starts_with(char::is_uppercase));
                Some((owner, name))
            })
            .collect();
        Self { listed, renames }
    }

    /// Whether `written` names `listed`, directly or through a rename here.
    fn names(&self, written: &str, listed: &str) -> bool {
        written == listed
            || self
                .renames
                .iter()
                .any(|(from, to)| from == listed && to == written)
    }

    /// An associated item written as a path has to show its type, or every
    /// `new` would be asked about.
    #[must_use]
    pub fn could_name(&self, reference: &Reference) -> bool {
        self.listed.iter().any(|&(owner, name)| {
            self.names(&reference.name, name)
                && match (reference.kind, owner, &reference.qualifier) {
                    (Kind::Path, Some(owner), Some(qualifier)) => {
                        qualifier == "Self" || self.names(qualifier, owner)
                    },
                    (Kind::Path, Some(_), None) => false,
                    (Kind::Method | Kind::Import, _, _) | (Kind::Path, None, _) => true,
                }
        })
    }
}

/// The `use a as b` pair a node declares.
#[must_use]
pub fn rename(node: &SyntaxNode) -> Option<(String, String)> {
    let tree = ast::UseTree::cast(node.clone())?;
    let alias = tree.rename()?.name()?.text().to_string();
    let original = tree.path()?.segment()?.name_ref()?.text().to_string();
    Some((original, alias))
}

/// `let _ = value;`, the statement and what it discards.
#[derive(Clone, Copy)]
pub struct Discard {
    pub range: TextRange,
    pub value: TextRange,
}

impl Discard {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let statement = ast::LetStmt::cast(node.clone())?;
        if !matches!(statement.pat()?, ast::Pat::WildcardPat(_)) {
            return None;
        }
        Some(Self {
            range: code_range(node),
            value: statement.initializer()?.syntax().text_range(),
        })
    }
}

/// A parameter written with an owned-looking type, where a report would point.
#[derive(Clone, Copy)]
pub struct ByValue {
    /// The type as written.
    pub range: TextRange,
    pub binding: TextRange,
}

/// A type that is visibly a reference, a pointer or a primitive needs no question.
fn visibly_cheap(ty: &ast::Type) -> bool {
    let text = ty.syntax().text().to_string();
    matches!(
        ty,
        ast::Type::RefType(_) | ast::Type::PtrType(_) | ast::Type::FnPtrType(_)
    ) || matches!(
        text.as_str(),
        "bool"
            | "char"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
            | "f32"
            | "f64"
            | "()"
    )
}

impl ByValue {
    /// The parameters of a function whose signature its author chooses: a free
    /// function or an inherent method, with the Rust ABI and no procedural
    /// macro around it.
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Vec<Self> {
        let Some(function) = ast::Fn::cast(node.clone()) else {
            return Vec::new();
        };
        let owner = node.parent().and_then(|list| list.parent());
        let chosen = match owner {
            Some(owner) => {
                !ast::Trait::can_cast(owner.kind())
                    && ast::Impl::cast(owner).is_none_or(|block| block.trait_().is_none())
            },
            None => true,
        };
        let foreign = function.abi().is_some_and(|abi| {
            abi.abi_string()
                .is_none_or(|text| text.syntax().text() != "\"Rust\"")
        });
        let procedural = function
            .attrs()
            .any(|attribute| attribute.syntax().text().to_string().contains("proc_macro"));
        let deferred = function.async_token().is_some();
        if !chosen || foreign || procedural || deferred || function.body().is_none() {
            return Vec::new();
        }
        function
            .param_list()
            .into_iter()
            .flat_map(|list| list.params())
            .filter_map(|parameter| {
                let ast::Pat::IdentPat(binding) = parameter.pat()? else {
                    return None;
                };
                let ty = parameter.ty()?;
                // A leading underscore says the value is meant to be dropped here.
                if binding
                    .name()
                    .is_some_and(|name| name.text().starts_with('_'))
                    || binding.mut_token().is_some()
                    || binding.ref_token().is_some()
                    || visibly_cheap(&ty)
                {
                    return None;
                }
                Some(Self {
                    range: ty.syntax().text_range(),
                    binding: binding.syntax().text_range(),
                })
            })
            .collect()
    }
}

/// A `match` with more than one arm.
#[derive(Clone, Copy)]
pub struct Matching {
    pub range: TextRange,
}

impl Matching {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let matching = ast::MatchExpr::cast(node.clone())?;
        (matching.match_arm_list()?.arms().count() > 1).then(|| Self {
            range: node.text_range(),
        })
    }
}

/// A public function that returns something and carries no `must_use` of its own.
#[derive(Clone, Copy)]
pub struct Computing {
    pub name: TextRange,
}

impl Computing {
    /// Everything the source alone decides; reachability and types are asked.
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        let public = function
            .visibility()
            .is_some_and(|visibility| visibility.syntax().text() == "pub");
        let in_trait = node
            .parent()
            .and_then(|list| list.parent())
            .is_some_and(|owner| {
                ast::Trait::can_cast(owner.kind())
                    || ast::Impl::cast(owner).is_some_and(|block| block.trait_().is_some())
            });
        let decided = function.attrs().any(|attribute| {
            let text = attribute.syntax().text().to_string();
            ["must_use", "no_mangle", "export_name", "proc_macro"]
                .iter()
                .any(|word| text.contains(word))
        });
        let returns = function
            .ret_type()
            .and_then(|written| written.ty())
            .is_some_and(|ty| !matches!(ty.syntax().text().to_string().as_str(), "()" | "!"));
        if !public || in_trait || decided || !returns || function.async_token().is_some() {
            return None;
        }
        Some(Self {
            name: function.name()?.syntax().text_range(),
        })
    }
}

/// An enum with at least two variants that no attribute macro rewrites.
#[derive(Clone, Copy)]
pub struct Enumeration {
    /// The whole node, which is what the worker is asked about.
    pub asked: TextRange,
    pub range: TextRange,
}

impl Enumeration {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let written = ast::Enum::cast(node.clone())?;
        let rewritten = written.attrs().any(|attribute| {
            attribute
                .meta()
                .is_some_and(|meta| meta.syntax().text().to_string().contains("::"))
        });
        let variants = written.variant_list()?.variants().count();
        (variants > 1 && !rewritten).then(|| Self {
            asked: node.text_range(),
            range: code_range(node),
        })
    }
}

/// A call of a path with one argument, which might be `drop` under some name.
#[derive(Clone, Copy)]
pub struct Calling {
    pub range: TextRange,
}

impl Calling {
    /// `renames` are not known here, so any one-argument call of a single path
    /// segment named `drop` is taken, plus the aliases the file declares.
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<(String, Self)> {
        let call = ast::CallExpr::cast(node.clone())?;
        let ast::Expr::PathExpr(callee) = call.expr()? else {
            return None;
        };
        let name = callee.path()?.segment()?.name_ref()?.text().to_string();
        (call.arg_list()?.args().count() == 1).then(|| {
            (
                name,
                Self {
                    range: node.text_range(),
                },
            )
        })
    }
}

/// A call written `value.clone()`.
#[derive(Clone, Copy)]
pub struct Cloning {
    pub range: TextRange,
}

impl Cloning {
    /// Clippy stays silent where the copy is what the code is after: borrowed,
    /// bound by reference or used as a receiver it could mutate.
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let call = ast::MethodCallExpr::cast(node.clone())?;
        if call.name_ref()?.text() != "clone" || call.arg_list()?.args().next().is_some() {
            return None;
        }
        let outer = node
            .ancestors()
            .skip(1)
            .find(|parent| ast::ParenExpr::cast(parent.clone()).is_none())?;
        let receiver = ast::MethodCallExpr::cast(outer.clone()).is_some_and(|parent| {
            parent
                .receiver()
                .is_some_and(|own| own.syntax().text_range().contains_range(node.text_range()))
        });
        let by_reference = ast::LetStmt::cast(outer.clone())
            .and_then(|statement| statement.pat())
            .is_some_and(|pattern| {
                pattern
                    .syntax()
                    .descendants_with_tokens()
                    .any(|element| element.kind() == SyntaxKind::REF_KW)
            });
        (!receiver && !by_reference && ast::RefExpr::cast(outer).is_none()).then(|| Self {
            range: node.text_range(),
        })
    }
}
