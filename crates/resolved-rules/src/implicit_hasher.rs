use crate::SourceEdit;
use ra_ap_syntax::{AstNode, TextRange, ast, ast::{HasGenericArgs, HasGenericParams, HasName, HasVisibility}};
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
    type_range: TextRange,
    type_text: String,
    generic_range: TextRange,
    generic_text: String,
    constructors: Vec<SourceEdit>,
    map: bool,
}

impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Vec<Self> {
        let Some(function) = ast::Fn::cast(node.clone()) else {
            return Vec::new();
        };
        if !function
            .visibility()
            .is_some_and(|visibility| visibility.syntax().text() == "pub")
            || function.syntax().ancestors().any(|ancestor| {
                ast::Fn::can_cast(ancestor.kind())
                    || ast::Impl::can_cast(ancestor.kind())
                    || ast::Trait::can_cast(ancestor.kind())
            })
        {
            return Vec::new();
        }
        let Some(parameters) = function.param_list() else {
            return Vec::new();
        };
        let Some(generic_range) = function
            .generic_param_list()
            .map(|params| params.syntax().text_range())
            .or_else(|| function.name().map(|name| TextRange::empty(name.syntax().text_range().end())))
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
                                matches!(segment.name_ref().map(|name| name.text().to_string()).as_deref(), Some("HashMap" | "HashSet"))
                                    && segment.generic_arg_list().is_some_and(|args| args.generic_args().count() == if segment.name_ref().is_some_and(|name| name.text() == "HashMap") { 2 } else { 1 })
                            })
                        })
                    })?;
                let arg_list = collection
                    .path()?
                    .segment()?
                    .generic_arg_list()?;
                let map = collection
                    .path()?
                    .segment()?
                    .name_ref()?
                    .text()
                    == "HashMap";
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
                        let path = match call.expr()? {
                            ast::Expr::PathExpr(path) => path.path()?,
                            _ => return None,
                        };
                        let call_text = path.syntax().text().to_string();
                        if !(call_text.ends_with("::new") || call_text.ends_with("::with_capacity"))
                            || !call_text.contains(if map { "HashMap" } else { "HashSet" })
                        {
                            return None;
                        }
                        Some(SourceEdit {
                            range: call.syntax().text_range(),
                            replacement: if call_text.ends_with("::new") {
                                format!("{}::default()", if map { "HashMap" } else { "HashSet" })
                            } else {
                                format!("{}::with_capacity_and_hasher({}, Default::default())", if map { "HashMap" } else { "HashSet" }, call.arg_list()?.args().next()?.syntax().text())
                            },
                        })
                    })
                    .collect();
                Some(Self {
                    range: type_range,
                    type_range,
                    type_text,
                    generic_range,
                    generic_text,
                    constructors,
                    map,
                })
            })
            .collect()
    }

    #[must_use]
    pub fn ask(&self) -> whippy_evidence::Ask {
        crate::ask(self.type_range, Want::ImplicitHasher)
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<(Candidate, Vec<SourceEdit>)> {
        let Answer::Holds(true) = facts.answer(self.ask().span, Want::ImplicitHasher)? else {
            return None;
        };
        let name = if self.map { "HashMap" } else { "HashSet" };
        let generics = self.generic_text.trim_matches(['<', '>']);
        let constructor_bound = if self.constructors.is_empty() { "" } else { " + Default" };
        let separator = if generics.is_empty() { "" } else { ", " };
        let insertion = format!("<{generics}{separator}S: ::std::hash::BuildHasher{constructor_bound}>");
        let mut edits = vec![
            SourceEdit { range: self.generic_range, replacement: insertion },
            SourceEdit { range: self.type_range, replacement: format!("{name}<{}, S>", self.type_text) },
        ];
        edits.extend(self.constructors.iter().cloned());
        Some((Candidate {
            lint: &LINT,
            range: self.range,
            message: if self.map {
                "parameter of type `HashMap` should be generalized over different hashers"
            } else {
                "parameter of type `HashSet` should be generalized over different hashers"
            },
        }, edits))
    }
}

#[cfg(test)]
#[path = "tests/implicit_hasher.rs"]
mod tests;
