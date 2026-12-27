use text_size::TextRange;
use whippy_levels::Lint;

pub struct Candidate {
    pub lint: &'static Lint<'static>,
    pub range: TextRange,
    pub message: &'static str,
}
