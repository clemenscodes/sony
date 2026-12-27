use crate::aggregate_root::AggregateRoot;
use crate::command::Command;
use crate::dispatch::Dispatch;
use crate::repository::Addition;
use crate::repository::Aggregates;
use crate::repository::Error;
use crate::repository::Identities;

pub trait SynchronousRepository<Aggregate: AggregateRoot> {
    type Error;

    fn try_read_aggregate(
        &self,
        identity: &Aggregate::Identity,
    ) -> Result<Aggregate, Error<Aggregate::Identity, Self::Error>>;

    fn try_read_aggregates(
        &self,
        identities: &Identities<Aggregate::Identity>,
    ) -> Result<Aggregates<Aggregate>, Self::Error>;

    fn try_add_aggregate(&self, aggregate: &Aggregate) -> Result<Addition, Self::Error>;

    fn try_save_aggregate(&self, aggregate: &Aggregate) -> Result<(), Self::Error>;

    fn try_change_aggregate<CommandType>(
        &self,
        dispatch: Dispatch<Aggregate::Identity, CommandType>,
    ) -> Result<CommandType::Outcome, Error<Aggregate::Identity, Self::Error>>
    where
        CommandType: Command<Aggregate> + Send + 'static,
        CommandType::Outcome: Send + 'static;

    fn try_delete_aggregate(
        &self,
        identity: &Aggregate::Identity,
    ) -> Result<Aggregate, Error<Aggregate::Identity, Self::Error>>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::fixture;

    #[test]
    fn an_addition_under_a_free_identity_keeps_the_aggregate_and_is_an_insertion() {
        let identifier: u32 = 1;
        let identity = fixture::Identity::from(identifier);
        let value_object: u32 = 2;
        let aggregate = fixture::Aggregate::from((identity, value_object));
        let synchronous_repository = fixture::repository::Repository::default();

        let addition = synchronous_repository.try_add_aggregate(&aggregate);

        let aggregate_outcome = synchronous_repository.try_read_aggregate(&identity);
        let insertion = Addition::Insertion;
        let addition_expectation = Ok(insertion);
        assert_eq!(addition, addition_expectation);
        let aggregate_outcome_expectation = Ok(aggregate);
        assert_eq!(aggregate_outcome, aggregate_outcome_expectation);
    }

    #[test]
    fn an_addition_under_an_occupied_identity_keeps_the_repository_aggregate_and_is_a_collision() {
        let identifier: u32 = 1;
        let identity = fixture::Identity::from(identifier);
        let repository_aggregate = fixture::Aggregate::from(identity);
        let value_object: u32 = 7;
        let aggregate = fixture::Aggregate::from((identity, value_object));
        let aggregate_sequence = [repository_aggregate];
        let synchronous_repository = fixture::repository::Repository::from_iter(aggregate_sequence);

        let addition = synchronous_repository.try_add_aggregate(&aggregate);

        let aggregate_outcome = synchronous_repository.try_read_aggregate(&identity);
        let collision = Addition::Collision;
        let addition_expectation = Ok(collision);
        assert_eq!(addition, addition_expectation);
        let aggregate_outcome_expectation = Ok(repository_aggregate);
        assert_eq!(aggregate_outcome, aggregate_outcome_expectation);
    }
}
