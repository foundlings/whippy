use crate::cast_lossless::Cast;
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::cast_sign_loss",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn question(cast: &Cast) -> Ask {
    let [_, expression] = cast.asks();
    Ask {
        span: expression.span,
        want: Want::CastSignLoss,
    }
}

#[must_use]
pub fn check(cast: &Cast, facts: &Facts) -> Option<Candidate> {
    let asked = question(cast);
    facts.holds(asked.span, asked.want).then_some(Candidate {
        lint: &LINT,
        range: cast.range,
        message: "casting this value to an unsigned integer may lose its sign",
    })
}
