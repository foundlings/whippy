use ra_ap_syntax::{AstNode, TextRange, ast};
use whippy_candidate::Candidate;
use whippy_evidence::{Answer, Ask, Facts, Span, Want};
use whippy_levels::{Level, Lint};

pub static LINT: Lint<'static> = Lint {
    name: "clippy::map_collect_result_unit",
    groups: &["clippy::default", "clippy::style"],
    default: Level::Warn,
};
pub struct Site {
    pub range: TextRange,
    result: TextRange,
}
impl Site {
    #[must_use]
    pub fn lower(node: &ra_ap_syntax::SyntaxNode) -> Option<Self> {
        let collect = ast::MethodCallExpr::cast(node.clone())?;
        if collect.name_ref()?.text() != "collect" {
            return None;
        }
        let ast::Expr::MethodCallExpr(map) = collect.receiver()? else {
            return None;
        };
        (map.name_ref()?.text() == "map").then_some(Self {
            range: node.text_range(),
            result: node.text_range(),
        })
    }
    #[must_use]
    pub fn ask(&self) -> Ask {
        Ask {
            span: Span {
                start: self.result.start().into(),
                end: self.result.end().into(),
            },
            want: Want::ResultUnit,
        }
    }
    #[must_use]
    pub fn check(&self, facts: &Facts) -> Option<Candidate> {
        (facts.answer(self.ask().span, Want::ResultUnit) == Some(&Answer::Holds(true))).then_some(
            Candidate {
                lint: &LINT,
                range: self.range,
                message: "`.map().collect()` can be replaced with `.try_for_each()`",
            },
        )
    }
}
#[cfg(test)]
#[path = "tests/map_collect_result_unit.rs"]
mod tests;
