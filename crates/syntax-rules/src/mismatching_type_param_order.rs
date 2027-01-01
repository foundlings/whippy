use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast, ast::HasGenericArgs};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::mismatching_type_param_order",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

#[derive(Clone)]
struct Argument {
    name: String,
    range: TextRange,
}

#[derive(Clone)]
pub struct Site {
    pub range: TextRange,
    target: Ask,
    target_name: String,
    arguments: Vec<Argument>,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let implementation = ast::Impl::cast(node.clone())?;
        if node.descendants().any(|child| ast::MacroCall::can_cast(child.kind())) {
            return None;
        }
        let target = implementation.self_ty()?;
        let ast::Type::PathType(path_type) = &target else {
            return None;
        };
        let path = path_type.path()?;
        if path.qualifier().is_some() {
            return None;
        }
        let segment = path.segment()?;
        let target_name = segment.name_ref()?.text().to_owned();
        let args = segment.generic_arg_list()?;
        let mut arguments = Vec::new();
        for argument in args.generic_args() {
            match argument {
                ast::GenericArg::LifetimeArg(_) => {}
                ast::GenericArg::TypeArg(argument) => {
                    let ty = argument.ty()?;
                    let ast::Type::PathType(path_type) = ty else {
                        return None;
                    };
                    let path = path_type.path()?;
                    if path.qualifier().is_some() {
                        return None;
                    }
                    let segment = path.segment()?;
                    if segment.generic_arg_list().is_some() {
                        return None;
                    }
                    let name = segment.name_ref()?;
                    arguments.push(Argument {
                        name: name.text().to_owned(),
                        range: name.text_range(),
                    });
                }
                ast::GenericArg::ConstArg(_) | ast::GenericArg::AssocTypeArg(_) => return None,
            }
        }
        if arguments.is_empty() {
            return None;
        }
        let range = node.text_range();
        Some(Self {
            range,
            target: Ask {
                span: Span {
                    start: target.syntax().text_range().start().into(),
                    end: target.syntax().text_range().end().into(),
                },
                want: Want::AdtTypeParameterNames,
            },
            target_name,
            arguments,
        })
    }

    #[must_use]
    pub fn question(&self) -> Ask {
        self.target
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Vec<(Candidate, String)> {
        let Some(Answer::AdtTypeParameterNames(type_parameters)) =
            facts.answer(self.target.span, self.target.want)
        else {
            return Vec::new();
        };
        self.arguments
            .iter()
            .enumerate()
            .filter_map(|(index, argument)| {
                let declared_index = type_parameters.iter().position(|name| name == &argument.name)?;
                if index == declared_index || index >= type_parameters.len() {
                    return None;
                }
                let message = format!(
                    "`{}` has a similarly named generic type parameter `{}` in its declaration, but in a different order",
                    self.target_name, argument.name
                );
                Some((
                    Candidate {
                        lint: &LINT,
                        range: argument.range,
                        message: "type parameter is in a different order",
                    },
                    message,
                ))
            })
            .collect()
    }

}
