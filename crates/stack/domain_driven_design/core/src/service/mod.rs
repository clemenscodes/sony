mod synchronous_service;

use crate::aggregate_root::AggregateRoot;
use crate::application_service::ApplicationService;
use crate::command::Command;
use crate::dispatch::Dispatch;
use crate::entity::Entity;
use crate::repository::{Error, Repository};
use core::future::Future;

pub use synchronous_service::SynchronousService;

type ServiceError<ServiceType, Aggregate> = Error<
    <Aggregate as Entity>::Identity,
    <<ServiceType as Service<Aggregate>>::Repository as Repository<Aggregate>>::Error,
>;

pub trait Service<Aggregate: AggregateRoot>: ApplicationService {
    type Repository: Repository<Aggregate>;

    fn repository(&self) -> &Self::Repository;

    fn try_dispatch_command<CommandType>(
        &self,
        dispatch: Dispatch<Aggregate::Identity, CommandType>,
    ) -> impl Future<Output = Result<CommandType::Outcome, ServiceError<Self, Aggregate>>> + Send
    where
        Self: Sync,
        Self::Repository: Sync,
        Aggregate::Identity: Send,
        CommandType: Command<Aggregate> + Send + 'static,
        CommandType::Outcome: Send + 'static,
    {
        async move {
            let repository = self.repository();
            repository.try_change_aggregate(dispatch).await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository::Aggregates;
    use crate::repository::Identities;
    use crate::tests::fixture;
    use crate::tests::helper;

    #[test]
    fn a_dispatch_changes_the_repository_aggregate_and_returns_the_outcome() {
        let identifier: u32 = 1;
        let identity = fixture::Identity::from(identifier);
        let aggregate = fixture::Aggregate::from(identity);
        let aggregate_sequence = [aggregate];
        let repository = fixture::repository::Repository::from_iter(aggregate_sequence);
        let service_repository = repository.clone();
        let service = fixture::service::Service::from(service_repository);
        let command = fixture::service::Command;
        let dispatch = Dispatch::from((identity, command));
        let dispatch_future = service.try_dispatch_command(dispatch);

        let outcome = helper::poll_future(dispatch_future);

        let aggregate_future = repository.try_read_aggregate(&identity);
        let aggregate_outcome = helper::poll_future(aggregate_future);
        let value_object: u32 = 1;
        let repository_aggregate = fixture::Aggregate::from((identity, value_object));
        let outcome_expectation = Ok(value_object);
        assert_eq!(outcome, outcome_expectation);
        let aggregate_outcome_expectation = Ok(repository_aggregate);
        assert_eq!(aggregate_outcome, aggregate_outcome_expectation);
    }

    #[test]
    fn a_dispatch_to_an_identity_the_repository_does_not_keep_is_an_error() {
        let identifier: u32 = 9;
        let identity = fixture::Identity::from(identifier);
        let repository = fixture::repository::Repository::default();
        let service = fixture::service::Service::from(repository);
        let command = fixture::service::Command;
        let dispatch = Dispatch::from((identity, command));
        let dispatch_future = service.try_dispatch_command(dispatch);

        let outcome = helper::poll_future(dispatch_future);

        let absence = Error::Absence { identity };
        let expectation = Err(absence);
        assert_eq!(outcome, expectation);
    }

    #[test]
    fn a_dispatch_leaves_every_aggregate_with_another_identity_as_it_was() {
        let identifier_sequence: [u32; 2] = [1, 2];
        let identity_sequence = identifier_sequence.map(fixture::Identity::from);
        let aggregate_sequence = identity_sequence.map(fixture::Aggregate::from);
        let repository = fixture::repository::Repository::from_iter(aggregate_sequence);
        let service_repository = repository.clone();
        let service = fixture::service::Service::from(service_repository);
        let command = fixture::service::Command;
        let [identity, ..] = identity_sequence;
        let dispatch = Dispatch::from((identity, command));
        let dispatch_future = service.try_dispatch_command(dispatch);

        let outcome = helper::poll_future(dispatch_future);

        let identities = Identities::from_iter(identity_sequence);
        let aggregates_future = repository.try_read_aggregates(&identities);
        let aggregates = helper::poll_future(aggregates_future);
        let value_object: u32 = 1;
        let repository_aggregate = fixture::Aggregate::from((identity, value_object));
        let [.., aggregate] = aggregate_sequence;
        let repository_aggregate_sequence = [repository_aggregate, aggregate];
        let expectation = Aggregates::from_iter(repository_aggregate_sequence);
        let outcome_expectation = Ok(value_object);
        assert_eq!(outcome, outcome_expectation);
        let aggregates_expectation = Ok(expectation);
        assert_eq!(aggregates, aggregates_expectation);
    }

    #[test]
    fn a_dispatch_the_repository_fails_on_is_an_error() {
        let identifier: u32 = 1;
        let identity = fixture::Identity::from(identifier);
        let error_repository = fixture::ErrorRepository;
        let service = fixture::service::Service::from(error_repository);
        let command = fixture::service::Command;
        let dispatch = Dispatch::from((identity, command));
        let dispatch_future = service.try_dispatch_command(dispatch);

        let outcome = helper::poll_future(dispatch_future);

        let repository_error = fixture::Error;
        let error = Error::Repository {
            error: repository_error,
        };
        let expectation = Err(error);
        assert_eq!(outcome, expectation);
    }

    #[test]
    fn two_concurrent_dispatches_to_the_same_aggregate_both_change_it() {
        let identifier: u32 = 1;
        let identity = fixture::Identity::from(identifier);
        let aggregate = fixture::Aggregate::from(identity);
        let aggregate_sequence = [aggregate];
        let repository = fixture::repository::Repository::from_iter(aggregate_sequence);
        let service_repository = repository.clone();
        let service = fixture::service::Service::from(service_repository);
        let command = fixture::service::Command;
        let dispatch = Dispatch::from((identity, command));
        let first_dispatch_future = service.try_dispatch_command(dispatch);
        let next_dispatch_future = service.try_dispatch_command(dispatch);
        let dispatch_futures = [first_dispatch_future, next_dispatch_future];

        let outcome_sequence = helper::poll_futures(dispatch_futures);

        let aggregate_future = repository.try_read_aggregate(&identity);
        let aggregate_outcome = helper::poll_future(aggregate_future);
        let value_object_sequence: [u32; 2] = [1, 2];
        let expectation = value_object_sequence.map(Ok);
        let [.., value_object] = value_object_sequence;
        let repository_aggregate = fixture::Aggregate::from((identity, value_object));
        assert_eq!(outcome_sequence, expectation);
        let aggregate_outcome_expectation = Ok(repository_aggregate);
        assert_eq!(aggregate_outcome, aggregate_outcome_expectation);
    }
}
