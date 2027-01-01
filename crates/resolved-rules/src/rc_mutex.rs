use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasGenericArgs, HasName, HasVisibility},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::rc_mutex",
    groups: &["clippy::restriction"],
    default: Level::Allow,
};

pub struct Site {
    pub range: TextRange,
    rc_path: TextRange,
    mutex_path: TextRange,
    exclusion: Option<Ask>,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let ast::Type::PathType(outer) = ast::Type::cast(node.clone())? else {
            return None;
        };
        let outer_path = outer.path()?;
        let arguments = outer_path.segment()?.generic_arg_list()?.generic_args();
        let ast::GenericArg::TypeArg(inner_type) = arguments.into_iter().next()? else {
            return None;
        };
        let ast::Type::PathType(inner) = inner_type.ty()? else {
            return None;
        };
        let inner_path = inner.path()?;
        let inner_arguments = inner_path.segment()?.generic_arg_list()?.generic_args();
        if inner_arguments.into_iter().next().is_none() {
            return None;
        }

        let owner = node.ancestors().find(|ancestor| {
            ast::Param::can_cast(ancestor.kind())
                || ast::RecordField::can_cast(ancestor.kind())
                || ast::TupleField::can_cast(ancestor.kind())
        })?;
        let exclusion = if ast::Param::can_cast(owner.kind()) {
            let function = owner.ancestors().find_map(ast::Fn::cast)?;
            Some(crate::ask(
                function.name()?.syntax().text_range(),
                Want::ExportedFunction,
            ))
        } else {
            let structure = owner.ancestors().find_map(ast::Struct::cast)?;
            let visibility = if let Some(field) = ast::RecordField::cast(owner.clone()) {
                field.visibility()
            } else {
                ast::TupleField::cast(owner)?.visibility()
            };
            if visibility.is_some_and(|v| matches!(v.kind(), ast::VisibilityKind::Pub)) {
                Some(crate::ask(
                    structure.name()?.syntax().text_range(),
                    Want::ExportedAdt,
                ))
            } else {
                None
            }
        };
        Some(Self {
            range: node.text_range(),
            rc_path: outer_path.syntax().text_range(),
            mutex_path: inner_path.syntax().text_range(),
            exclusion,
        })
    }

    #[must_use]
    pub fn asks(&self) -> Vec<Ask> {
        let asks = vec![
            crate::ask(self.rc_path, Want::BuiltinTypePath),
            crate::ask(self.mutex_path, Want::BuiltinTypePath),
        ];
        self.exclusion.into_iter().chain(asks).collect()
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let rc = crate::ask(self.rc_path, Want::BuiltinTypePath);
        let mutex = crate::ask(self.mutex_path, Want::BuiltinTypePath);
        if !matches!(facts.answer(rc.span, rc.want), Some(Answer::Listed(Some(path))) if path == "rc::Rc")
            || !matches!(facts.answer(mutex.span, mutex.want), Some(Answer::Listed(Some(path))) if matches!(path.as_str(),"sync::Mutex" | "sync::mutex::Mutex" | "sync::poison::mutex::Mutex"))
            || self.exclusion.is_some_and(|exclusion| {
                !matches!(
                    facts.answer(exclusion.span, exclusion.want),
                    Some(Answer::Holds(false))
                )
            })
        {
            return None;
        }
        Some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "usage of `Rc<Mutex<_>>`",
        })
    }
}
