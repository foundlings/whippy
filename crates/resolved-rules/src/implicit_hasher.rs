use crate::SourceEdit;
use ra_ap_syntax::{
    AstNode, TextRange, ast,
    ast::{HasArgList, HasGenericArgs, HasGenericParams, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::implicit_hasher",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,

    type_text: String,
    generic_range: TextRange,
    generic_text: String,
    constructors: Vec<SourceEdit>,
    map: bool,
    implementation: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Vec<Self> {
        if let Some(implementation) = ast::Impl::cast(node.clone()) {
            return Self::lower_impl(&implementation);
        }
        let Some(function) = ast::Fn::cast(node.clone()) else {
            return Vec::new();
        };
        if !function
            .visibility()
            .is_some_and(|visibility| visibility.syntax().text() == "pub")
            || !node
                .parent()
                .is_some_and(|parent| ast::SourceFile::can_cast(parent.kind()))
        {
            return Vec::new();
        }
        let Some(parameters) = function.param_list() else {
            return Vec::new();
        };
        let Some(generic_range) = function
            .generic_param_list()
            .map(|params| params.syntax().text_range())
            .or_else(|| {
                function
                    .name()
                    .map(|name| TextRange::empty(name.syntax().text_range().end()))
            })
        else {
            return Vec::new();
        };
        let generic_text = function
            .generic_param_list()
            .map_or_else(String::new, |params| params.syntax().text().to_string());
        parameters
            .params()
            .filter_map(|parameter| {
                let ty = parameter.ty()?;
                let collection = ty
                    .syntax()
                    .descendants()
                    .filter_map(ast::PathType::cast)
                    .find(|path| {
                        path.path().is_some_and(|path| {
                            path.segment().is_some_and(|segment| {
                                matches!(
                                    segment
                                        .name_ref()
                                        .map(|name| name.text().to_string())
                                        .as_deref(),
                                    Some("HashMap" | "HashSet")
                                ) && segment.generic_arg_list().is_some_and(|args| {
                                    args.generic_args().count()
                                        == if segment
                                            .name_ref()
                                            .is_some_and(|name| name.text() == "HashMap")
                                        {
                                            2
                                        } else {
                                            1
                                        }
                                })
                            })
                        })
                    })?;
                let arg_list = collection.path()?.segment()?.generic_arg_list()?;
                let map = collection.path()?.segment()?.name_ref()?.text() == "HashMap";
                let args = arg_list.generic_args().collect::<Vec<_>>();
                let type_text = args
                    .iter()
                    .map(|argument| argument.syntax().text().to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                let type_range = collection.syntax().text_range();
                let constructors = function
                    .body()?
                    .syntax()
                    .descendants()
                    .filter_map(ast::CallExpr::cast)
                    .filter_map(|call| {
                        if call.syntax().ancestors().find_map(ast::Fn::cast).as_ref()
                            != Some(&function)
                        {
                            return None;
                        }
                        let path = match call.expr()? {
                            ast::Expr::PathExpr(path) => path.path()?,
                            _ => return None,
                        };
                        let call_text = path.syntax().text().to_string();
                        if !(call_text.ends_with("::new") || call_text.ends_with("::with_capacity"))
                            || !path.qualifier()?.segment()?.name_ref()?.text().eq(if map {
                                "HashMap"
                            } else {
                                "HashSet"
                            })
                        {
                            return None;
                        }
                        Some(SourceEdit {
                            range: call.syntax().text_range(),
                            replacement: if call_text.ends_with("::new") {
                                format!("{}::default()", if map { "HashMap" } else { "HashSet" })
                            } else {
                                format!(
                                    "{}::with_capacity_and_hasher({}, Default::default())",
                                    if map { "HashMap" } else { "HashSet" },
                                    call.arg_list()?.args().next()?.syntax().text()
                                )
                            },
                        })
                    })
                    .collect();
                Some(Self {
                    range: type_range,
                    type_text,
                    generic_range,
                    generic_text: generic_text.clone(),
                    constructors,
                    map,
                    implementation: false,
                })
            })
            .collect()
    }

    fn lower_impl(implementation: &ast::Impl) -> Vec<Self> {
        if implementation.trait_().is_none() {
            return Vec::new();
        }
        let Some(self_type) = implementation.self_ty() else {
            return Vec::new();
        };
        let Some(impl_token) = implementation.impl_token() else {
            return Vec::new();
        };
        let generic_range = implementation
            .generic_param_list()
            .map(|params| params.syntax().text_range())
            .unwrap_or_else(|| TextRange::empty(impl_token.text_range().end()));
        let generic_text = implementation
            .generic_param_list()
            .map_or_else(String::new, |params| params.syntax().text().to_string());
        let constructors = implementation
            .syntax()
            .descendants()
            .filter_map(ast::CallExpr::cast)
            .filter_map(constructor_edit)
            .collect::<Vec<_>>();
        self_type
            .syntax()
            .descendants()
            .filter_map(ast::PathType::cast)
            .filter_map(|collection| {
                let segment = collection.path()?.segment()?;
                let name = segment.name_ref()?.text().to_string();
                let map = name == "HashMap";
                if !map && name != "HashSet" {
                    return None;
                }
                let args = segment
                    .generic_arg_list()?
                    .generic_args()
                    .collect::<Vec<_>>();
                if args.len() != if map { 2 } else { 1 } {
                    return None;
                }
                Some(Self {
                    range: collection.syntax().text_range(),
                    type_text: args
                        .iter()
                        .map(|arg| arg.syntax().text().to_string())
                        .collect::<Vec<_>>()
                        .join(", "),
                    generic_range,
                    generic_text: generic_text.clone(),
                    constructors: constructors.clone(),
                    map,
                    implementation: true,
                })
            })
            .collect()
    }

    #[must_use]
    pub fn questions(&self) -> impl Iterator<Item = whippy_evidence::Ask> + '_ {
        std::iter::once(crate::ask(self.range, Want::ImplicitHasher)).chain(
            self.constructors.iter().map(|edit| {
                crate::ask(edit.range, Want::HasherConstructor(crate::span(self.range)))
            }),
        )
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, Vec<SourceEdit>)> {
        let Answer::Holds(true) = facts.answer(crate::span(self.range), Want::ImplicitHasher)?
        else {
            return None;
        };
        let name = if self.map { "HashMap" } else { "HashSet" };
        let generics = self
            .generic_text
            .strip_prefix('<')
            .and_then(|s| s.strip_suffix('>'))
            .unwrap_or(&self.generic_text);
        let mut matching = self
            .constructors
            .iter()
            .filter(|edit| {
                facts.holds(
                    crate::span(edit.range),
                    Want::HasherConstructor(crate::span(self.range)),
                )
            })
            .peekable();
        let constructor_bound = if matching.peek().is_none() {
            ""
        } else {
            " + Default"
        };
        let separator = if generics.is_empty() { "" } else { ", " };
        let insertion =
            format!("<{generics}{separator}S: ::std::hash::BuildHasher{constructor_bound}>");
        let mut edits = vec![
            SourceEdit {
                range: self.generic_range,
                replacement: insertion,
            },
            SourceEdit {
                range: self.range,
                replacement: format!("{name}<{}, S>", self.type_text),
            },
        ];
        edits.extend(matching.cloned());
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: if self.implementation && self.map {
                    "impl for `HashMap` should be generalized over different hashers"
                } else if self.implementation {
                    "impl for `HashSet` should be generalized over different hashers"
                } else if self.map {
                    "parameter of type `HashMap` should be generalized over different hashers"
                } else {
                    "parameter of type `HashSet` should be generalized over different hashers"
                },
            },
            edits,
        ))
    }
}

fn constructor_edit(call: ast::CallExpr) -> Option<SourceEdit> {
    let path = match call.expr()? {
        ast::Expr::PathExpr(path) => path.path()?,
        _ => return None,
    };
    let call_text = path.syntax().text().to_string();
    let with_capacity = call_text.ends_with("::with_capacity");
    if !with_capacity && !call_text.ends_with("::new") {
        return None;
    }
    let name = path.qualifier()?.segment()?.name_ref()?.text().to_string();
    if name != "HashMap" && name != "HashSet" {
        return None;
    }
    let replacement = if with_capacity {
        format!(
            "{name}::with_capacity_and_hasher({}, Default::default())",
            call.arg_list()?.args().next()?.syntax().text()
        )
    } else {
        format!("{name}::default()")
    };
    Some(SourceEdit {
        range: call.syntax().text_range(),
        replacement,
    })
}

#[cfg(test)]
#[path = "tests/implicit_hasher.rs"]
mod tests;
