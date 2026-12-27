mod candidate_decision;
mod conjunction;
mod disjunction;
mod negation;

use crate::layer::DomainLayer;
use crate::layer::Layer;

pub use candidate_decision::CandidateDecision;
pub use conjunction::Conjunction;
pub use disjunction::Disjunction;
pub use negation::Negation;

pub trait Specification<Candidate>: Layer<Layer = DomainLayer> {
    fn decide_acceptance(&self, candidate: &Candidate) -> CandidateDecision;
}
