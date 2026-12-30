use ra_ap_syntax::{AstNode, SyntaxNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::fn_params_excessive_bools",
    groups: &["clippy::pedantic"],
    default: Level::Allow,
};

pub struct BooleanParameters {
    declaration: TextRange,
    parameters: Vec<TextRange>,
}

impl BooleanParameters {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if !ast::Fn::can_cast(node.kind()) {
            return None;
        }
        let function = ast::Fn::cast(node.clone())?;
        let owner = node.parent()?;
        if function.abi().is_some()
            || ast::AssocItemList::can_cast(owner.kind())
            || ast::ExternItemList::can_cast(owner.kind())
        {
            return None;
        }
        let parameters = function
            .param_list()?
            .params()
            .filter(|parameter| {
                parameter
                    .ty()
                    .is_some_and(|ty| crate::spelling(ty.syntax(), &["bool"]))
            })
            .map(|parameter| parameter.syntax().text_range())
            .collect::<Vec<_>>();
        if parameters.is_empty() {
            return None;
        }
        Some(Self {
            declaration: crate::item_span(node)?,
            parameters,
        })
    }

    #[must_use]
    pub fn check(&self, threshold: u64, excluded: &[TextRange]) -> Option<Candidate> {
        let count = self
            .parameters
            .iter()
            .filter(|parameter| {
                !excluded
                    .iter()
                    .any(|range| range.contains_range(**parameter))
            })
            .fold(0u64, |count, _| count.saturating_add(1));
        (count > threshold).then_some(Candidate {
            lint: &LINT,
            range: self.declaration,
            message: "too many bools in function parameters",
        })
    }
}
