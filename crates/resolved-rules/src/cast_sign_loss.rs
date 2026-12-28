use crate::cast_lossless::Cast;
use whippy_candidate::Candidate;
use whippy_evidence::{Ask, CastModel, Facts, Want};

pub static LINT: whippy_levels::Lint<'static> = whippy_levels::Lint {
    name: "clippy::cast_sign_loss",
    groups: &["clippy::pedantic"],
    default: whippy_levels::Level::Allow,
};

#[must_use]
pub fn question(cast: &Cast, model: CastModel) -> Ask {
    let [_, expression] = cast.asks();
    Ask {
        span: expression.span,
        want: match model {
            CastModel::Values => Want::CastSignLoss,
            CastModel::Clippy => Want::ClippyCastSignLoss,
        },
    }
}

#[must_use]
pub fn check(cast: &Cast, facts: &Facts, model: CastModel) -> Option<Candidate> {
    let asked = question(cast, model);
    facts
        .holds(asked.span, asked.want)
        .then(|| finding(cast.range))
}

#[must_use]
pub fn expanded(
    range: ra_ap_syntax::TextRange,
    cast: &whippy_evidence::TemplateCast,
) -> Option<Candidate> {
    matches!(cast.sign_loss, Ok(true)).then(|| finding(range))
}

fn finding(range: ra_ap_syntax::TextRange) -> Candidate {
    Candidate {
        lint: &LINT,
        range,
        message: "casting this value to an unsigned integer may lose its sign",
    }
}
