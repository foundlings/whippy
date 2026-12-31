//! Active attribute facts shared by the item-level attribute rules.
use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, HasAttrs},
};

pub struct Item {
    pub scope: TextRange,
    pub kind: OwnerKind,
    pub attributes: Vec<Attribute>,
    pub function: Option<ImplicitRustFunction>,
    pub first_outer: Option<TextRange>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OwnerKind {
    ExternCrate,
    Other,
}

pub struct ImplicitRustFunction(pub TextRange);

impl ImplicitRustFunction {
    fn lower(node: &SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        if function.abi().is_some()
            || function.body().is_none()
            || node
                .parent()
                .is_some_and(|parent| parent.kind() == SyntaxKind::ASSOC_ITEM_LIST)
        {
            return None;
        }
        Some(Self(crate::item_span(node)?))
    }
}

pub struct Attribute {
    pub path: String,
    pub form: Form,
    pub style: ast::AttrKind,
    pub range: TextRange,
    pub source: TextRange,
    pub presence: Presence,
}

pub enum Presence {
    Written,
    Conditional(TextRange),
}

pub enum Form {
    Word,
    Value(Vec<String>),
    List(Vec<Argument>),
    UnsafeWord,
    DocComment,
    Condition,
}

pub struct Argument {
    pub tokens: Vec<String>,
    pub range: TextRange,
}

impl Item {
    #[must_use]
    pub fn owner(attr: &ast::AnyAttr) -> Option<SyntaxNode> {
        let owner = attr.syntax().parent()?;
        if attr.kind().is_outer() {
            return Some(owner);
        }
        if matches!(
            owner.kind(),
            SyntaxKind::ASSOC_ITEM_LIST
                | SyntaxKind::EXTERN_ITEM_LIST
                | SyntaxKind::ITEM_LIST
                | SyntaxKind::MATCH_ARM_LIST
        ) {
            return owner.parent();
        }
        if owner.kind() == SyntaxKind::STMT_LIST {
            let block = owner.parent()?;
            return Some(
                block
                    .parent()
                    .filter(|node| ast::Fn::can_cast(node.kind()))
                    .unwrap_or(owner),
            );
        }
        Some(owner)
    }

    #[must_use]
    pub fn scope(node: &SyntaxNode) -> TextRange {
        ast::AnyHasAttrs::cast(node.clone())
            .and_then(|owner| owner.inner_attributes_node())
            .map_or(node.text_range(), |inner| inner.text_range())
    }

    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let owner = ast::AnyHasAttrs::cast(node.clone())?;
        let supports_mixed =
            ast::Item::can_cast(node.kind()) || ast::AssocItem::can_cast(node.kind());
        let mut first_outer = None;
        let mut attributes = Vec::new();
        for attr in ast::attrs_with_doc_including_inner(&owner).chain(
            owner
                .attrs_with_doc()
                .filter(|attr| attr.kind().is_inner() && owner.inner_attributes_node().is_none()),
        ) {
            if supports_mixed && attr.kind().is_outer() && first_outer.is_none() {
                first_outer = Some(attr.syntax().text_range());
            }
            match attr {
                ast::AnyAttr::Attr(attr) => {
                    if let Some(meta) = attr.meta() {
                        lower(
                            meta,
                            attr.kind(),
                            attr.syntax().text_range(),
                            Presence::Written,
                            &mut attributes,
                        );
                    }
                },
                ast::AnyAttr::DocComment(comment) => attributes.push(Attribute {
                    path: "doc".into(),
                    form: Form::DocComment,
                    style: comment.kind(),
                    range: comment.syntax().text_range(),
                    source: comment.syntax().text_range(),
                    presence: Presence::Written,
                }),
            }
        }
        let function = attributes
            .iter()
            .any(|attr| attr.path == "no_mangle")
            .then(|| ImplicitRustFunction::lower(node))
            .flatten();
        let repeated = attributes.len() > 1
            || attributes.first().is_some_and(
                |attr| matches!(&attr.form, Form::List(arguments) if arguments.len() > 1),
            );
        let conditional_extern = ast::ExternCrate::can_cast(node.kind())
            && attributes
                .iter()
                .any(|attr| matches!(attr.presence, Presence::Conditional(_)));
        (repeated || function.is_some() || conditional_extern).then(|| Self {
            scope: Self::scope(node),
            kind: if ast::ExternCrate::can_cast(node.kind()) {
                OwnerKind::ExternCrate
            } else {
                OwnerKind::Other
            },
            attributes,
            function,
            first_outer,
        })
    }

    pub fn active(
        &self,
        applies: impl Fn(TextRange) -> bool + Clone,
    ) -> impl Iterator<Item = &Attribute> + Clone {
        self.attributes
            .iter()
            .filter(move |attr| match attr.presence {
                Presence::Written => true,
                Presence::Conditional(condition) => applies(condition),
            })
    }
}

fn lower(
    meta: ast::Meta,
    style: ast::AttrKind,
    source: TextRange,
    presence: Presence,
    attributes: &mut Vec<Attribute>,
) {
    let range = meta.syntax().text_range();
    let Some((path, form)) = (match meta {
        ast::Meta::CfgMeta(_) => {
            attributes.push(Attribute {
                path: "cfg".into(),
                form: Form::Condition,
                style,
                range,
                source,
                presence,
            });
            return;
        },
        ast::Meta::CfgAttrMeta(group) => {
            for child in group.metas() {
                lower(
                    child,
                    style,
                    source,
                    Presence::Conditional(range),
                    attributes,
                );
            }
            return;
        },
        ast::Meta::PathMeta(meta) => meta.path().map(|path| (path, Form::Word)),
        ast::Meta::KeyValueMeta(meta) => meta.path().zip(meta.expr()).map(|(path, expression)| {
            (
                path,
                Form::Value(
                    tokens(expression.syntax())
                        .map(|token| token.text().to_owned())
                        .collect(),
                ),
            )
        }),
        ast::Meta::TokenTreeMeta(meta) => meta
            .path()
            .zip(meta.token_tree())
            .map(|(path, tree)| (path, Form::List(arguments(&tree)))),
        ast::Meta::UnsafeMeta(meta) => meta
            .meta()
            .and_then(|meta| meta.as_simple_path())
            .map(|path| (path, Form::UnsafeWord)),
    }) else {
        return;
    };
    attributes.push(Attribute {
        path: tokens(path.syntax())
            .map(|token| token.text().to_owned())
            .collect(),
        form,
        style,
        range: match presence {
            Presence::Written => source,
            Presence::Conditional(_) => range,
        },
        source,
        presence,
    });
}

fn tokens(node: &SyntaxNode) -> impl Iterator<Item = ra_ap_syntax::SyntaxToken> {
    node.descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia())
}

enum ArgumentState {
    Empty,
    Flat(Argument),
    Nested,
}

fn arguments(tree: &ast::TokenTree) -> Vec<Argument> {
    let mut arguments = Vec::new();
    let mut current = ArgumentState::Empty;
    for piece in ast::TokenTreeChildren::new(tree) {
        match piece {
            NodeOrToken::Node(_) => current = ArgumentState::Nested,
            NodeOrToken::Token(token) if token.kind() == SyntaxKind::COMMA => {
                if let ArgumentState::Flat(argument) =
                    std::mem::replace(&mut current, ArgumentState::Empty)
                {
                    arguments.push(argument);
                }
            },
            NodeOrToken::Token(token) => match &mut current {
                ArgumentState::Empty => {
                    current = ArgumentState::Flat(Argument {
                        tokens: vec![token.text().to_owned()],
                        range: token.text_range(),
                    })
                },
                ArgumentState::Flat(argument) => {
                    argument.tokens.push(token.text().to_owned());
                    argument.range = argument.range.cover(token.text_range());
                },
                ArgumentState::Nested => {},
            },
        }
    }
    if let ArgumentState::Flat(argument) = current {
        arguments.push(argument);
    }
    arguments
}
