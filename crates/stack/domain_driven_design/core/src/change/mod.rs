use crate::layer::ApplicationLayer;
use crate::layer::Layer;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Change<Aggregate, Outcome> {
    aggregate: Aggregate,
    outcome: Outcome,
}

impl<Aggregate, Outcome> From<(Aggregate, Outcome)> for Change<Aggregate, Outcome> {
    fn from((aggregate, outcome): (Aggregate, Outcome)) -> Self {
        Self { aggregate, outcome }
    }
}

impl<Aggregate, Outcome> From<Change<Aggregate, Outcome>> for (Aggregate, Outcome) {
    fn from(change: Change<Aggregate, Outcome>) -> Self {
        let Change { aggregate, outcome } = change;
        (aggregate, outcome)
    }
}

impl<Aggregate, Outcome> Layer for Change<Aggregate, Outcome> {
    type Layer = ApplicationLayer;
}

impl<Aggregate, Outcome> Change<Aggregate, Outcome> {
    pub fn aggregate(&self) -> &Aggregate {
        &self.aggregate
    }

    pub fn outcome(self) -> Outcome {
        self.outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_keeps_the_aggregate_it_is_made_from() {
        let aggregate: u32 = 3;
        let outcome = "the counter rose";
        let change = Change::from((aggregate, outcome));

        let change_aggregate = *change.aggregate();

        let expectation: u32 = 3;
        assert_eq!(change_aggregate, expectation);
    }

    #[test]
    fn a_change_keeps_the_outcome_it_is_made_from() {
        let aggregate: u32 = 3;
        let outcome = "the counter rose";
        let change = Change::from((aggregate, outcome));

        let command_outcome = change.outcome();

        let expectation = "the counter rose";
        assert_eq!(command_outcome, expectation);
    }

    #[test]
    fn a_change_yields_its_aggregate_and_its_outcome_by_value() {
        let aggregate: u32 = 3;
        let outcome = "the counter rose";
        let change = Change::from((aggregate, outcome));

        let (change_aggregate, command_outcome) = <(u32, &str)>::from(change);

        let aggregate_expectation: u32 = 3;
        assert_eq!(change_aggregate, aggregate_expectation);
        let outcome_expectation = "the counter rose";
        assert_eq!(command_outcome, outcome_expectation);
    }
}
