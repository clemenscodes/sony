mod addition;
mod aggregates;
mod error;
mod identities;
mod synchronous_repository;

use crate::aggregate_root::AggregateRoot;
use crate::command::Command;
use crate::dispatch::Dispatch;
use core::future::Future;

pub use addition::Addition;
pub use aggregates::Aggregates;
pub use error::Error;
pub use identities::Identities;
pub use synchronous_repository::SynchronousRepository;

pub trait Repository<Aggregate: AggregateRoot> {
    type Error;

    fn try_read_aggregate(
        &self,
        identity: &Aggregate::Identity,
    ) -> impl Future<Output = Result<Aggregate, Error<Aggregate::Identity, Self::Error>>> + Send;

    fn try_read_aggregates(
        &self,
        identities: &Identities<Aggregate::Identity>,
    ) -> impl Future<Output = Result<Aggregates<Aggregate>, Self::Error>> + Send;

    fn try_add_aggregate(
        &self,
        aggregate: &Aggregate,
    ) -> impl Future<Output = Result<Addition, Self::Error>> + Send;

    fn try_save_aggregate(
        &self,
        aggregate: &Aggregate,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send;

    fn try_change_aggregate<CommandType>(
        &self,
        dispatch: Dispatch<Aggregate::Identity, CommandType>,
    ) -> impl Future<Output = Result<CommandType::Outcome, Error<Aggregate::Identity, Self::Error>>> + Send
    where
        CommandType: Command<Aggregate> + Send + 'static,
        CommandType::Outcome: Send + 'static;

    fn try_delete_aggregate(
        &self,
        identity: &Aggregate::Identity,
    ) -> impl Future<Output = Result<Aggregate, Error<Aggregate::Identity, Self::Error>>> + Send;
}

#[cfg(test)]
mod tests {
    use super::Addition;
    use super::Repository;
    use crate::tests::fixture;
    use crate::tests::helper;

    #[test]
    fn an_addition_under_a_free_identity_keeps_the_aggregate_and_is_an_insertion() {
        let identifier: u32 = 1;
        let identity = fixture::Identity::from(identifier);
        let value_object: u32 = 2;
        let aggregate = fixture::Aggregate::from((identity, value_object));
        let repository = fixture::repository::Repository::default();
        let addition_future = repository.try_add_aggregate(&aggregate);

        let addition = helper::poll_future(addition_future);

        let aggregate_future = repository.try_read_aggregate(&identity);
        let aggregate_outcome = helper::poll_future(aggregate_future);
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
        let repository = fixture::repository::Repository::from_iter(aggregate_sequence);
        let addition_future = repository.try_add_aggregate(&aggregate);

        let addition = helper::poll_future(addition_future);

        let aggregate_future = repository.try_read_aggregate(&identity);
        let aggregate_outcome = helper::poll_future(aggregate_future);
        let collision = Addition::Collision;
        let addition_expectation = Ok(collision);
        assert_eq!(addition, addition_expectation);
        let aggregate_outcome_expectation = Ok(repository_aggregate);
        assert_eq!(aggregate_outcome, aggregate_outcome_expectation);
    }
}
