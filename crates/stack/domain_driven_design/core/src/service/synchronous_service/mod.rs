use crate::aggregate_root::AggregateRoot;
use crate::application_service::ApplicationService;
use crate::command::Command;
use crate::dispatch::Dispatch;
use crate::entity::Entity;
use crate::repository::{Error, SynchronousRepository};

type SynchronousServiceError<ServiceType, Aggregate> = Error<
    <Aggregate as Entity>::Identity,
    <<ServiceType as SynchronousService<Aggregate>>::Repository as SynchronousRepository<
        Aggregate,
    >>::Error,
>;

pub trait SynchronousService<Aggregate: AggregateRoot>: ApplicationService {
    type Repository: SynchronousRepository<Aggregate>;

    fn repository(&self) -> &Self::Repository;

    fn try_dispatch_command<CommandType>(
        &self,
        dispatch: Dispatch<Aggregate::Identity, CommandType>,
    ) -> Result<CommandType::Outcome, SynchronousServiceError<Self, Aggregate>>
    where
        CommandType: Command<Aggregate> + Send + 'static,
        CommandType::Outcome: Send + 'static,
    {
        let repository = self.repository();
        repository.try_change_aggregate(dispatch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repository::Aggregates;
    use crate::repository::Identities;
    use crate::tests::fixture;

    #[test]
    fn a_dispatch_changes_the_repository_aggregate_and_returns_the_outcome() {
        let identifier: u32 = 1;
        let identity = fixture::Identity::from(identifier);
        let aggregate = fixture::Aggregate::from(identity);
        let aggregate_sequence = [aggregate];
        let synchronous_repository = fixture::repository::Repository::from_iter(aggregate_sequence);
        let service_repository = synchronous_repository.clone();
        let synchronous_service = fixture::service::SynchronousService::from(service_repository);
        let command = fixture::service::Command;
        let dispatch = Dispatch::from((identity, command));

        let outcome = synchronous_service.try_dispatch_command(dispatch);

        let aggregate_outcome = synchronous_repository.try_read_aggregate(&identity);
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
        let synchronous_repository = fixture::repository::Repository::default();
        let synchronous_service =
            fixture::service::SynchronousService::from(synchronous_repository);
        let command = fixture::service::Command;
        let dispatch = Dispatch::from((identity, command));

        let outcome = synchronous_service.try_dispatch_command(dispatch);

        let absence = Error::Absence { identity };
        let expectation = Err(absence);
        assert_eq!(outcome, expectation);
    }

    #[test]
    fn a_dispatch_leaves_every_aggregate_with_another_identity_as_it_was() {
        let identifier_sequence: [u32; 2] = [1, 2];
        let identity_sequence = identifier_sequence.map(fixture::Identity::from);
        let aggregate_sequence = identity_sequence.map(fixture::Aggregate::from);
        let synchronous_repository = fixture::repository::Repository::from_iter(aggregate_sequence);
        let service_repository = synchronous_repository.clone();
        let synchronous_service = fixture::service::SynchronousService::from(service_repository);
        let command = fixture::service::Command;
        let [identity, ..] = identity_sequence;
        let dispatch = Dispatch::from((identity, command));

        let outcome = synchronous_service.try_dispatch_command(dispatch);

        let identities = Identities::from_iter(identity_sequence);
        let aggregates = synchronous_repository.try_read_aggregates(&identities);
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
        let synchronous_service = fixture::service::SynchronousService::from(error_repository);
        let command = fixture::service::Command;
        let dispatch = Dispatch::from((identity, command));

        let outcome = synchronous_service.try_dispatch_command(dispatch);

        let repository_error = fixture::Error;
        let error = Error::Repository {
            error: repository_error,
        };
        let expectation = Err(error);
        assert_eq!(outcome, expectation);
    }
}
