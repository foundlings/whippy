//! Replace a direct `Option` branch with `Option::map`.
use crate::{maybe_flow_support as support, pattern_sites::holds};
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange, ast,
    ast::{HasArgList, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, StandardVariant, StandardItem, Type, Origin, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::manual_map",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UnitPolicy {
    AllowMap,
    SuppressMap,
}

enum Mapping {
    Direct,
    UnitMethod(Rewrite),
    Extended(Rewrite),
}

impl Mapping {
    fn rewrite(&self, policy: UnitPolicy) -> Option<&Rewrite> {
        match self {
            Self::Direct => None,
            Self::UnitMethod(edit) => (policy == UnitPolicy::AllowMap).then_some(edit),
            Self::Extended(edit) => Some(edit),
        }
    }
}

pub struct Site {
    pub range: TextRange,
    some_pattern: Ask,
    fallback: Option<Ask>,
    rewrite: Mapping,
    some_result: Ask,
    none_result: Ask,
    before_adjustment: Ask,
    after_adjustment: Ask,
    unit_result: Ask,
    unadjusted_value: Ask,
}

impl Site {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let expression = ast::Expr::cast(node.clone())?;
        if crate::constant_context::contains(node) {
            return None;
        }
        let branch = Branch::lower(&expression)?;
        let (pattern, depth) = peel_refs(branch.pattern)?;
        let some_pattern = support::single_variant(&pattern, "Some", StandardVariant::OptionSome)?;
        let ast::Pat::TupleStructPat(tuple) = pattern else {
            return None;
        };
        let field =
            crate::pattern_sites::unparenthesized(crate::pattern_sites::tuple_field(&tuple)?)?;
        let some_body = crate::pattern_sites::peel_body(branch.success.clone(), false)?;
        let (some_body, constructor) = unsafe_tail(some_body)?;
        let none_body = crate::pattern_sites::peel_body(branch.failure.clone(), false)?;
        let mapped = support::constructor_argument(&some_body, "Some")?;
        let (mapped, payload) = unsafe_tail(mapped)?;
        let context = match (constructor, payload) {
            (Block::Unsafe, _) | (_, Block::Unsafe) => Context::Wrap,
            _ if matches!(mapped, ast::Expr::CallExpr(_)) && in_unsafe_block(node) => {
                Context::Enclosing
            },
            _ => Context::Plain,
        };
        let destructured = matches!(field, ast::Pat::TuplePat(_) | ast::Pat::SlicePat(_));
        let composite = matches!(expression, ast::Expr::MatchExpr(_))
            && context == Context::Plain
            && (matches!(&mapped, ast::Expr::BlockExpr(block) if block.modifier().is_none() && block.label().is_none())
                || matches!(mapped, ast::Expr::MatchExpr(_))
                || matches!(&mapped, ast::Expr::MacroExpr(mac) if mac.macro_call().and_then(|call| call.path()?.segment()?.name_ref()).is_some_and(|name| name.text() == "vec")));
        if !(composite
            || simple_map_value(&mapped)
            || destructured && matches!(mapped, ast::Expr::TupleExpr(_)))
            || has_control_transfer(&mapped)
        {
            return None;
        }
        let extended = composite
            || context != Context::Plain
            || depth != 0
            || branch.fallback.is_none()
            || branch.borrowed_fallback
            || some_body != branch.success
            || none_body != branch.failure
            || !simple_field(&field);
        let rewrite = if extended || matches!(mapped, ast::Expr::MethodCallExpr(_)) {
            let edit = Rewrite::lower(
                branch.input,
                depth,
                field,
                &mapped,
                branch.fallback.is_none(),
                branch.braces,
                context,
            );
            if extended {
                Mapping::Extended(edit?)
            } else {
                edit.map_or(Mapping::Direct, Mapping::UnitMethod)
            }
        } else {
            Mapping::Direct
        };
        let want = if composite || matches!(mapped, ast::Expr::CallExpr(_)) {
            Want::UnadjustedMapCall
        } else {
            Want::UnadjustedExpression
        };
        Some(Self {
            range: branch.range,
            some_pattern,
            fallback: branch.fallback,
            rewrite,
            some_result: support::constructor_ask(&some_body, "Some")?,
            none_result: support::unit_variant_ask(&none_body, "None")?,
            before_adjustment: crate::pattern_sites::ask(&expression, Want::Type),
            after_adjustment: crate::pattern_sites::ask(&expression, Want::Receiver),
            unit_result: crate::pattern_sites::ask(&mapped, Want::Unit),
            unadjusted_value: crate::pattern_sites::ask(&mapped, want),
        })
    }

    pub fn questions(&self, policy: UnitPolicy) -> impl Iterator<Item = Ask> {
        [
            self.some_pattern,
            self.some_result,
            self.none_result,
            self.before_adjustment,
            self.after_adjustment,
            self.unit_result,
            self.unadjusted_value,
        ]
        .into_iter()
        .chain(self.fallback)
        .chain(
            self.rewrite
                .rewrite(policy)
                .into_iter()
                .flat_map(|r| r.questions.iter().copied().chain(r.edit.question())),
        )
    }

    #[must_use]
    pub fn check(&self, facts: &Facts, policy: UnitPolicy) -> Option<(Candidate, Option<&str>)> {
        let Some(Answer::Holds(unit)) = facts.answer(self.unit_result.span, self.unit_result.want)
        else {
            return None;
        };
        let edit = if *unit {
            if policy == UnitPolicy::SuppressMap {
                return None;
            }
            Some(self.rewrite.rewrite(policy)?)
        } else {
            self.rewrite.rewrite(UnitPolicy::SuppressMap)
        };
        if self.fallback.is_some_and(|ask| !holds(facts, ask))
            || edit.is_some_and(|r| !r.valid(facts))
            || ![self.some_pattern, self.some_result, self.none_result]
                .into_iter()
                .all(|ask| holds(facts, ask))
            || !same_adjusted_type(facts, self.before_adjustment, self.after_adjustment)
            || !holds(facts, self.unadjusted_value)
        {
            return None;
        }
        Some((
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "manual implementation of `Option::map`",
            },
            edit.and_then(|r| r.edit.text(facts)),
        ))
    }
}

fn same_adjusted_type(facts: &Facts, before: Ask, after: Ask) -> bool {
    matches!(
        (facts.answer(before.span, before.want), facts.answer(after.span, after.want)),
        (Some(Answer::Type(before)), Some(Answer::Type(after))) if before == after
    )
}

struct Branch {
    range: TextRange,
    input: ast::Expr,
    pattern: ast::Pat,
    success: ast::Expr,
    failure: ast::Expr,
    fallback: Option<Ask>,
    borrowed_fallback: bool,
    braces: bool,
}

fn peel_refs(mut pattern: ast::Pat) -> Option<(ast::Pat, usize)> {
    let mut count = 0;
    while let ast::Pat::RefPat(reference) = pattern {
        pattern = reference.pat()?;
        count += 1;
    }
    Some((pattern, count))
}

impl Branch {
    fn lower(expression: &ast::Expr) -> Option<Self> {
        if let ast::Expr::IfExpr(branch) = expression {
            let ast::Expr::LetExpr(condition) = branch.condition()? else {
                return None;
            };
            let ast::ElseBranch::Block(otherwise) = branch.else_branch()? else {
                return None;
            };
            return Some(Self {
                range: TextRange::new(
                    branch.if_token()?.text_range().start(),
                    branch.syntax().text_range().end(),
                ),
                input: condition.expr()?,
                pattern: condition.pat()?,
                success: ast::Expr::BlockExpr(branch.then_branch()?),
                failure: ast::Expr::BlockExpr(otherwise),
                fallback: None,
                borrowed_fallback: false,
                braces: branch
                    .syntax()
                    .parent()
                    .is_some_and(|node| ast::IfExpr::can_cast(node.kind())),
            });
        }
        let ast::Expr::MatchExpr(matching) = expression else {
            return None;
        };
        let (first, second) = support::two_arms(matching)?;
        let (success, failure) = if support::is_variant_name(&peel_refs(first.pat()?)?.0, "Some") {
            (first, second)
        } else {
            (second, first)
        };
        let (fallback, depth) = peel_refs(failure.pat()?)?;
        let fallback = if support::is_variant_name(&fallback, "None") {
            Some(support::variant(&fallback, StandardVariant::OptionNone))
        } else if matches!(fallback, ast::Pat::WildcardPat(_))
            && success.syntax().text_range().start() < failure.syntax().text_range().start()
        {
            None
        } else {
            return None;
        };
        Some(Self {
            range: support::match_range(matching)?,
            input: matching.expr()?,
            pattern: success.pat()?,
            success: success.expr()?,
            failure: failure.expr()?,
            fallback,
            borrowed_fallback: depth != 0,
            braces: false,
        })
    }
}

enum Block {
    Plain,
    Unsafe,
}

#[derive(PartialEq, Eq)]
enum Context {
    Plain,
    Enclosing,
    Wrap,
}

fn unsafe_tail(expr: ast::Expr) -> Option<(ast::Expr, Block)> {
    if let ast::Expr::BlockExpr(block) = &expr
        && block.unsafe_token().is_some()
    {
        let body = block.stmt_list()?;
        if block.label().is_some() || body.statements().next().is_some() {
            return None;
        }
        return Some((body.tail_expr()?, Block::Unsafe));
    }
    Some((expr, Block::Plain))
}

fn in_unsafe_block(node: &SyntaxNode) -> bool {
    node.ancestors()
        .skip(1)
        .take_while(|parent| !ast::Fn::can_cast(parent.kind()))
        .filter_map(ast::BlockExpr::cast)
        .any(|block| block.unsafe_token().is_some())
}

enum Edit {
    Fixed(String),
    Forward {
        question: Ask,
        function: String,
        closure: String,
    },
}

impl Edit {
    fn question(&self) -> Option<Ask> {
        match self {
            Self::Fixed(_) => None,
            Self::Forward { question, .. } => Some(*question),
        }
    }

    fn text(&self, facts: &Facts) -> Option<&str> {
        match self {
            Self::Fixed(text) => Some(text),
            Self::Forward {
                question,
                function,
                closure,
            } => {
                let Answer::Holds(available) = facts.answer(question.span, question.want)? else {
                    return None;
                };
                Some(if *available { function } else { closure })
            },
        }
    }
}

struct Rewrite {
    questions: Vec<Ask>,
    edit: Edit,
}

impl Rewrite {
    fn lower(
        mut input: ast::Expr,
        depth: usize,
        field: ast::Pat,
        mapped: &ast::Expr,
        wild: bool,
        braces: bool,
        context: Context,
    ) -> Option<Self> {
        let mut references = Vec::new();
        while let ast::Expr::RefExpr(reference) = input {
            references.push(reference.mut_token().is_some());
            input = reference.expr()?;
        }
        if depth > references.len() {
            return None;
        }
        let mut questions = vec![crate::pattern_sites::ask(&input, Want::Type)];
        let (parameter, borrow) = if let ast::Pat::IdentPat(binding) = &field {
            if binding.pat().is_some() {
                return None;
            }
            questions.push(crate::pattern_sites::ask(
                binding,
                Want::WrittenIdentifierBinding,
            ));
            let name = binding.name()?.text().to_string();
            if binding.ref_token().is_some() {
                (name, Some(binding.mut_token().is_some()))
            } else if binding.mut_token().is_none() {
                (name, None)
            } else {
                return None;
            }
        } else {
            if wild
                || !matches!(
                    field,
                    ast::Pat::TuplePat(_) | ast::Pat::SlicePat(_) | ast::Pat::WildcardPat(_)
                )
            {
                return None;
            }
            for binding in field.syntax().descendants().filter_map(ast::IdentPat::cast) {
                if binding.ref_token().is_some() || binding.pat().is_some() {
                    return None;
                }
                questions.push(crate::pattern_sites::ask(
                    &binding,
                    Want::WrittenIdentifierBinding,
                ));
            }
            (field.syntax().to_string(), None)
        };
        let mode = borrow.or_else(|| {
            (depth < references.len()).then(|| references.iter().skip(depth).all(|m| *m))
        });
        if mode.is_some() && support::same_written_name(mapped, &parameter) {
            return None;
        }
        let projection = match mode {
            Some(true) => ".as_mut()",
            Some(false) => ".as_ref()",
            None => "",
        };
        let receiver = if matches!(
            input,
            ast::Expr::PathExpr(_)
                | ast::Expr::CallExpr(_)
                | ast::Expr::MethodCallExpr(_)
                | ast::Expr::FieldExpr(_)
                | ast::Expr::ParenExpr(_)
        ) {
            input.syntax().to_string()
        } else {
            format!("({})", input.syntax())
        };
        let render = |body: &str| {
            let text = format!("{receiver}{projection}.map({body})");
            if braces {
                format!("{{ {text} }}")
            } else {
                text
            }
        };
        let edit = if context == Context::Wrap {
            Edit::Fixed(render(&format!(
                "|{parameter}| unsafe {{ {} }}",
                mapped.syntax()
            )))
        } else if let ast::Expr::CallExpr(call) = mapped
            && let Some(arg) = call.arg_list()?.args().next()
            && matches!(&arg, ast::Expr::PathExpr(path) if path.syntax().text() == parameter.as_str())
            && call.arg_list()?.args().count() == 1
        {
            let callee = call.expr()?;
            let function = render(&callee.syntax().to_string());
            if context == Context::Enclosing {
                Edit::Forward {
                    question: crate::pattern_sites::ask(call, Want::MapFunctionItem),
                    function,
                    closure: render(&format!("|{parameter}| {}", mapped.syntax())),
                }
            } else {
                questions.push(support::item(&callee, StandardItem::Identity));
                Edit::Fixed(function)
            }
        } else {
            Edit::Fixed(render(&format!("|{parameter}| {}", mapped.syntax())))
        };
        Some(Self { questions, edit })
    }

    fn valid(&self, facts: &Facts) -> bool {
        self.questions.iter().all(|ask| if ask.want == Want::Type {
            matches!(facts.type_of(ask.span), Some(Type::Adt {origin: Origin::Builtin,path,..}) if path=="option::Option")
        } else {holds(facts,*ask)})
    }
}

fn simple_field(field: &ast::Pat) -> bool {
    match field {
        ast::Pat::IdentPat(binding) => {
            binding.pat().is_none()
                && binding.ref_token().is_none()
                && binding.mut_token().is_none()
        },
        ast::Pat::WildcardPat(_) => true,
        _ => false,
    }
}

fn simple_map_value(expression: &ast::Expr) -> bool {
    matches!(
        expression,
        ast::Expr::PathExpr(_)
            | ast::Expr::Literal(_)
            | ast::Expr::BinExpr(_)
            | ast::Expr::PrefixExpr(_)
            | ast::Expr::CallExpr(_)
            | ast::Expr::MethodCallExpr(_)
            | ast::Expr::IndexExpr(_)
    )
}

fn has_control_transfer(expression: &ast::Expr) -> bool {
    expression.syntax().descendants().any(|node| {
        ast::Expr::cast(node).is_some_and(|expression| {
            matches!(
                expression,
                ast::Expr::TryExpr(_)
                    | ast::Expr::ReturnExpr(_)
                    | ast::Expr::BreakExpr(_)
                    | ast::Expr::ContinueExpr(_)
                    | ast::Expr::AwaitExpr(_)
            )
        })
    })
}

#[cfg(test)]
#[path = "tests/manual_map.rs"]
mod tests;
