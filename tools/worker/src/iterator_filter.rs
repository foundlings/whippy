//! Prove the iterator item, predicate owner and closure binding independently.
use crate::{
    answer::node,
    definition,
    iterator_maps::{
        Container, Sema, argument, bare, canonical_type, function_of, local_of, method_owner,
        one_parameter, resolved_type, simple_tail,
    },
};
use ra_ap_syntax::{SourceFile, ast, ast::HasArgList};
use whippy_evidence::{Answer, Definition, Origin, Owner, Reason, Span};

pub(crate) enum Predicate {
    Some,
    Ok,
}

impl Predicate {
    fn expected(&self) -> (Container, &'static str, &'static str) {
        match self {
            Self::Some => (Container::Option, "option::Option", "is_some"),
            Self::Ok => (Container::Result, "result::Result", "is_ok"),
        }
    }

    fn associated(&self, sema: &Sema<'_>, expr: &ast::Expr) -> Result<bool, Reason> {
        let Some(function) = function_of(sema, expr)? else {
            return Ok(false);
        };
        let (_, expected_path, expected_name) = self.expected();
        Ok(matches!(definition::function_definition(sema.db, function),
            Definition::Method { owner: Owner::Inherent { origin: Origin::Builtin, path }, name }
                if path == expected_path && name == expected_name))
    }

    fn callback(&self, sema: &Sema<'_>, expr: ast::Expr) -> Result<bool, Reason> {
        let ast::Expr::ClosureExpr(closure) = expr else {
            return self.associated(sema, &expr);
        };
        let mut pattern = one_parameter(&closure)?.pat().ok_or(Reason::NoNode)?;
        while let ast::Pat::RefPat(reference) = pattern {
            pattern = reference.pat().ok_or(Reason::NoNode)?;
        }
        let ast::Pat::IdentPat(binding) = pattern else {
            return Ok(false);
        };
        let local = sema.to_def(&binding).ok_or(Reason::Unresolved)?;
        let body = simple_tail(closure.body().ok_or(Reason::NoNode)?, false)?;
        let (owner, _, name) = self.expected();
        let input = match body {
            ast::Expr::MethodCallExpr(call) => {
                if call.name_ref().ok_or(Reason::NoNode)?.text() != name
                    || method_owner(sema, &call)? != Some(owner)
                    || call
                        .arg_list()
                        .ok_or(Reason::NoNode)?
                        .args()
                        .next()
                        .is_some()
                {
                    return Ok(false);
                }
                call.receiver().ok_or(Reason::NoNode)?
            },
            ast::Expr::CallExpr(call) => {
                if !self.associated(sema, &call.expr().ok_or(Reason::NoNode)?)? {
                    return Ok(false);
                }
                let mut args = call.arg_list().ok_or(Reason::NoNode)?.args();
                let first = args.next().ok_or(Reason::NoNode)?;
                if args.next().is_some() {
                    return Ok(false);
                }
                first
            },
            _ => return Ok(false),
        };
        Ok(local_of(sema, &bare(input)?)? == Some(local))
    }

    pub(crate) fn answer(
        &self,
        sema: &Sema<'_>,
        source: &SourceFile,
        span: Span,
    ) -> Result<Answer, Reason> {
        let call = node::<ast::MethodCallExpr>(source, span).ok_or(Reason::NoNode)?;
        if call.name_ref().ok_or(Reason::NoNode)?.text() != "filter"
            || method_owner(sema, &call)? != Some(Container::Iterator)
        {
            return Ok(Answer::Holds(false));
        }
        let receiver = call.receiver().ok_or(Reason::NoNode)?;
        let item = resolved_type(sema, &receiver)?
            .iterator_item(sema.db)
            .ok_or(Reason::UnknownType)?;
        let (_, expected_path, _) = self.expected();
        Ok(Answer::Holds(
            canonical_type(sema, &item, expected_path) && self.callback(sema, argument(&call)?)?,
        ))
    }
}
