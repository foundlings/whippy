//! Rust item and binding names conventionally use lowercase snake case.
use ra_ap_syntax::{
    AstNode, SyntaxNode, TextRange,
    ast::{self, HasAttrs, HasName},
};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "non_snake_case",
    groups: &["nonstandard-style"],
    default: Level::Warn,
};

pub enum Site {
    Item(Candidate),
    Pattern(Binding),
}

pub struct Binding {
    pub range: TextRange,
    pattern: TextRange,
}

impl Binding {
    #[must_use]
    pub fn question(&self) -> Ask {
        Ask {
            span: Span {
                start: self.pattern.start().into(),
                end: self.pattern.end().into(),
            },
            want: Want::IrrefutableBindingPattern,
        }
    }

    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        let ask = self.question();
        matches!(facts.answer(ask.span, ask.want), Some(Answer::Holds(true))).then_some(Candidate {
            lint: &LINT,
            range: self.range,
            message: "variable should have a snake case name",
        })
    }
}

fn needs_snake_case(name: &ast::Name) -> bool {
    let spelling = name.text().trim_start_matches("r#");
    let normalized = spelling.trim_matches('_');
    !normalized.contains("__") && normalized.chars().any(|c| !c.to_lowercase().eq([c]))
}

#[must_use]
pub fn lower(node: &SyntaxNode) -> Option<Site> {
    if let Some(parameter) = ast::LifetimeParam::cast(node.clone()) {
        let lifetime = parameter.lifetime()?;
        let spelling = lifetime.text().trim_start_matches('\'').trim_matches('_');
        return (spelling.contains("__") || spelling.chars().any(|c| !c.to_lowercase().eq([c])))
            .then(|| {
                Site::Item(Candidate {
                    lint: &LINT,
                    range: lifetime.syntax().text_range(),
                    message: "lifetime should have a snake case name",
                })
            });
    }
    let (name, message) = if let Some(item) = ast::Fn::cast(node.clone()) {
        if item.abi().is_some()
            && item
                .attrs()
                .any(|attr| attr.simple_name().as_deref() == Some("no_mangle"))
        {
            return None;
        }
        (
            item.name()?,
            "function or method should have a snake case name",
        )
    } else if let Some(item) = ast::Module::cast(node.clone()) {
        (item.name()?, "module should have a snake case name")
    } else if let Some(item) = ast::RecordField::cast(node.clone()) {
        (
            item.name()?,
            "structure field should have a snake case name",
        )
    } else {
        // Bare names in patterns can also refer to constants or unit variants.
        let item = ast::IdentPat::cast(node.clone())?;
        let name = item.name()?;
        return (item.at_token().is_none() && needs_snake_case(&name)).then(|| {
            Site::Pattern(Binding {
                range: name.syntax().text_range(),
                pattern: node.text_range(),
            })
        });
    };
    needs_snake_case(&name).then(|| {
        Site::Item(Candidate {
            lint: &LINT,
            range: name.syntax().text_range(),
            message,
        })
    })
}

#[cfg(test)]
#[path = "tests/non_snake_case.rs"]
mod tests;
