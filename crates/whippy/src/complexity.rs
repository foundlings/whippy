use ra_ap_syntax::{SyntaxNode, ast};
use whippy_candidate::Candidate;
use whippy_clippy_config::settings::Settings;
use whippy_resolved_rules::large_const_arrays;
use whippy_syntax_rules::{cognitive_complexity, too_many_lines, type_complexity};

#[derive(Default)]
pub(crate) struct Metrics {
    lengths: Vec<too_many_lines::Function>,
    bodies: Vec<cognitive_complexity::Body>,
    annotations: Vec<type_complexity::Annotation>,
    pub(crate) constants: Vec<large_const_arrays::Constant>,
}

impl Metrics {
    pub(crate) fn observe(&mut self, node: &SyntaxNode) {
        self.lengths.extend(too_many_lines::Function::lower(node));
        self.bodies.extend(cognitive_complexity::Body::lower(node));
        self.constants
            .extend(large_const_arrays::Constant::lower(node));
    }

    pub(crate) fn observe_type(&mut self, ty: &ast::Type) {
        self.annotations
            .extend(type_complexity::Annotation::lower(ty));
    }

    pub(crate) fn type_candidates(&self, settings: &Settings) -> Vec<Candidate> {
        self.annotations
            .iter()
            .filter_map(|annotation| annotation.check(settings.type_complexity_threshold))
            .collect()
    }

    pub(crate) fn function_candidates(
        &self,
        settings: &Settings,
    ) -> impl Iterator<Item = Candidate> {
        self.lengths
            .iter()
            .filter_map(|site| site.check(settings.too_many_lines_threshold))
            .chain(
                self.bodies
                    .iter()
                    .filter_map(|site| site.check(settings.cognitive_complexity_threshold)),
            )
    }
}

pub(crate) fn masks_nested_type(annotations: &[Candidate], candidate: &Candidate) -> bool {
    annotations
        .iter()
        .take_while(|annotation| annotation.range.start() <= candidate.range.start())
        .any(|annotation| annotation.range.contains_range(candidate.range))
}
