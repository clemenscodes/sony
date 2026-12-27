pub mod spawner;

mod error;
mod request;

pub use error::Error;

use request::Request;
use spawner::Spawner;
use stack_domain_driven_design_core::adapter::Adapter;
use stack_domain_driven_design_core::aggregate_root::AggregateRoot;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::dispatch::Dispatch;
use stack_domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use stack_domain_driven_design_core::port::{DrivenPort, Port};
use stack_domain_driven_design_core::repository;
use stack_domain_driven_design_core::repository::{Addition, Aggregates, Identities};

type RepositoryError<Identity> = repository::Error<Identity, Error>;
use std::collections::BTreeMap;
use tokio::runtime::TryCurrentError;
use tokio::sync::{mpsc, oneshot};

#[derive(Debug)]
pub struct Repository<Identity, Aggregate> {
    request_sender: mpsc::Sender<Request<Identity, Aggregate>>,
}

impl<Identity, Aggregate> Clone for Repository<Identity, Aggregate> {
    fn clone(&self) -> Self {
        let request_sender = self.request_sender.clone();
        Self { request_sender }
    }
}

impl<Identity, Aggregate> Layer for Repository<Identity, Aggregate> {
    type Layer = InfrastructureLayer;
}

impl<Identity, Aggregate> Adapter for Repository<Identity, Aggregate> {}

impl<Identity, Aggregate> Port for Repository<Identity, Aggregate> {}

impl<Identity, Aggregate> DrivenPort for Repository<Identity, Aggregate> {}

impl<Identity, Aggregate> Repository<Identity, Aggregate>
where
    Identity: Ord + Clone + Send + 'static,
    Aggregate: AggregateRoot<Identity = Identity> + Send + 'static,
{
    async fn try_request_change<ChangeType, Outcome>(
        &self,
        change: ChangeType,
    ) -> Result<Outcome, Error>
    where
        ChangeType: FnOnce(&mut BTreeMap<Identity, Aggregate>) -> Outcome + Send + 'static,
        Outcome: Send + 'static,
    {
        let Self { request_sender } = self;
        let (response_sender, response_receiver) = oneshot::channel();
        let request = Request::from((change, response_sender));
        let request_outcome = request_sender.send(request).await.map_err(Error::from);
        let response = response_receiver.await.map_err(Error::from);
        request_outcome.and(response)
    }

    fn try_block_change<ChangeType, Outcome>(&self, change: ChangeType) -> Result<Outcome, Error>
    where
        ChangeType: FnOnce(&mut BTreeMap<Identity, Aggregate>) -> Outcome + Send + 'static,
        Outcome: Send + 'static,
    {
        let Self { request_sender } = self;
        let (response_sender, response_receiver) = oneshot::channel();
        let request = Request::from((change, response_sender));
        let request_outcome = request_sender.blocking_send(request).map_err(Error::from);
        let response = response_receiver.blocking_recv().map_err(Error::from);
        request_outcome.and(response)
    }

    fn compose_aggregate_read(
        identity: &Identity,
    ) -> impl FnOnce(
        &mut BTreeMap<Identity, Aggregate>,
    ) -> Result<Aggregate, RepositoryError<Identity>>
    + Send
    + 'static {
        let aggregate_identity = identity.clone();
        move |aggregates: &mut BTreeMap<Identity, Aggregate>| {
            let maybe_stored_aggregate = aggregates.get(&aggregate_identity).cloned();
            maybe_stored_aggregate.ok_or(RepositoryError::Absence {
                identity: aggregate_identity,
            })
        }
    }

    fn compose_aggregates_read(
        identities: &Identities<Identity>,
    ) -> impl FnOnce(&mut BTreeMap<Identity, Aggregate>) -> Aggregates<Aggregate> + Send + 'static
    {
        let aggregate_identities = identities.clone();
        move |aggregates: &mut BTreeMap<Identity, Aggregate>| {
            let stored_aggregate = |identity: &Identity| aggregates.get(identity).cloned();
            aggregate_identities
                .into_iter()
                .filter_map(stored_aggregate)
                .collect()
        }
    }

    fn compose_aggregate_addition(
        aggregate: &Aggregate,
    ) -> impl FnOnce(&mut BTreeMap<Identity, Aggregate>) -> Addition + Send + 'static {
        let stored_aggregate = aggregate.clone();
        move |aggregates: &mut BTreeMap<Identity, Aggregate>| {
            let identity = stored_aggregate.identity().clone();
            match aggregates.get(&identity) {
                Some(..) => Addition::Collision,
                None => {
                    aggregates.insert(identity, stored_aggregate);
                    Addition::Insertion
                }
            }
        }
    }

    fn compose_aggregate_save(
        aggregate: &Aggregate,
    ) -> impl FnOnce(&mut BTreeMap<Identity, Aggregate>) + Send + 'static {
        let stored_aggregate = aggregate.clone();
        move |aggregates: &mut BTreeMap<Identity, Aggregate>| {
            let identity = stored_aggregate.identity().clone();
            aggregates.insert(identity, stored_aggregate);
        }
    }

    fn compose_aggregate_change<CommandType>(
        dispatch: Dispatch<Identity, CommandType>,
    ) -> impl FnOnce(
        &mut BTreeMap<Identity, Aggregate>,
    ) -> Result<CommandType::Outcome, RepositoryError<Identity>>
    + Send
    + 'static
    where
        CommandType: Command<Aggregate> + Send + 'static,
        CommandType::Outcome: Send + 'static,
    {
        move |aggregates: &mut BTreeMap<Identity, Aggregate>| {
            let identity = dispatch.identity();
            match aggregates.get(&identity).cloned() {
                Some(aggregate) => {
                    let command = dispatch.command();
                    let change = command.change_aggregate(aggregate);
                    let stored_aggregate = change.aggregate().clone();
                    let outcome = change.outcome();
                    aggregates.insert(identity, stored_aggregate);
                    Ok(outcome)
                }
                None => Err(RepositoryError::Absence { identity }),
            }
        }
    }

    fn compose_aggregate_deletion(
        identity: &Identity,
    ) -> impl FnOnce(
        &mut BTreeMap<Identity, Aggregate>,
    ) -> Result<Aggregate, RepositoryError<Identity>>
    + Send
    + 'static {
        let aggregate_identity = identity.clone();
        move |aggregates: &mut BTreeMap<Identity, Aggregate>| {
            let maybe_stored_aggregate = aggregates.remove(&aggregate_identity);
            maybe_stored_aggregate.ok_or(RepositoryError::Absence {
                identity: aggregate_identity,
            })
        }
    }
}

impl<Identity, Aggregate> TryFrom<()> for Repository<Identity, Aggregate>
where
    Identity: Ord + Send + 'static,
    Aggregate: Send + 'static,
{
    type Error = TryCurrentError;

    fn try_from(_: ()) -> Result<Self, Self::Error> {
        let spawner = Spawner::try_from(())?;
        let repository = Self::from(&spawner);
        Ok(repository)
    }
}

impl<Identity, Aggregate> From<&Spawner> for Repository<Identity, Aggregate>
where
    Identity: Ord + Send + 'static,
    Aggregate: Send + 'static,
{
    fn from(spawner: &Spawner) -> Self {
        let request_capacity = Self::REQUEST_CAPACITY;
        let (request_sender, mut request_receiver) = mpsc::channel(request_capacity);
        let mut aggregates = BTreeMap::new();
        let actor = async move {
            while let Some(request) = request_receiver.recv().await {
                let aggregate_request: Request<Identity, Aggregate> = request;
                aggregate_request.modify_aggregates(&mut aggregates);
            }
        };
        spawner.spawn_task(actor);
        Self { request_sender }
    }
}

impl<Identity, Aggregate> Repository<Identity, Aggregate> {
    const REQUEST_CAPACITY: usize = 8;
}

impl<Identity, Aggregate> repository::Repository<Aggregate> for Repository<Identity, Aggregate>
where
    Identity: Ord + Clone + Send + Sync + 'static,
    Aggregate: AggregateRoot<Identity = Identity> + Send + Sync + 'static,
{
    type Error = Error;

    async fn try_read_aggregate(
        &self,
        identity: &Identity,
    ) -> Result<Aggregate, RepositoryError<Identity>> {
        let aggregate_read = Self::compose_aggregate_read(identity);
        self.try_request_change(aggregate_read).await?
    }

    async fn try_read_aggregates(
        &self,
        identities: &Identities<Identity>,
    ) -> Result<Aggregates<Aggregate>, Self::Error> {
        let aggregates_read = Self::compose_aggregates_read(identities);
        self.try_request_change(aggregates_read).await
    }

    async fn try_add_aggregate(&self, aggregate: &Aggregate) -> Result<Addition, Self::Error> {
        let aggregate_addition = Self::compose_aggregate_addition(aggregate);
        self.try_request_change(aggregate_addition).await
    }

    async fn try_save_aggregate(&self, aggregate: &Aggregate) -> Result<(), Self::Error> {
        let aggregate_save = Self::compose_aggregate_save(aggregate);
        self.try_request_change(aggregate_save).await
    }

    async fn try_change_aggregate<CommandType>(
        &self,
        dispatch: Dispatch<Identity, CommandType>,
    ) -> Result<CommandType::Outcome, RepositoryError<Identity>>
    where
        CommandType: Command<Aggregate> + Send + 'static,
        CommandType::Outcome: Send + 'static,
    {
        let aggregate_change = Self::compose_aggregate_change(dispatch);
        self.try_request_change(aggregate_change).await?
    }

    async fn try_delete_aggregate(
        &self,
        identity: &Identity,
    ) -> Result<Aggregate, RepositoryError<Identity>> {
        let aggregate_deletion = Self::compose_aggregate_deletion(identity);
        self.try_request_change(aggregate_deletion).await?
    }
}

impl<Identity, Aggregate> repository::SynchronousRepository<Aggregate>
    for Repository<Identity, Aggregate>
where
    Identity: Ord + Clone + Send + 'static,
    Aggregate: AggregateRoot<Identity = Identity> + Send + 'static,
{
    type Error = Error;

    fn try_read_aggregate(
        &self,
        identity: &Identity,
    ) -> Result<Aggregate, RepositoryError<Identity>> {
        let aggregate_read = Self::compose_aggregate_read(identity);
        self.try_block_change(aggregate_read)?
    }

    fn try_read_aggregates(
        &self,
        identities: &Identities<Identity>,
    ) -> Result<Aggregates<Aggregate>, Self::Error> {
        let aggregates_read = Self::compose_aggregates_read(identities);
        self.try_block_change(aggregates_read)
    }

    fn try_add_aggregate(&self, aggregate: &Aggregate) -> Result<Addition, Self::Error> {
        let aggregate_addition = Self::compose_aggregate_addition(aggregate);
        self.try_block_change(aggregate_addition)
    }

    fn try_save_aggregate(&self, aggregate: &Aggregate) -> Result<(), Self::Error> {
        let aggregate_save = Self::compose_aggregate_save(aggregate);
        self.try_block_change(aggregate_save)
    }

    fn try_change_aggregate<CommandType>(
        &self,
        dispatch: Dispatch<Identity, CommandType>,
    ) -> Result<CommandType::Outcome, RepositoryError<Identity>>
    where
        CommandType: Command<Aggregate> + Send + 'static,
        CommandType::Outcome: Send + 'static,
    {
        let aggregate_change = Self::compose_aggregate_change(dispatch);
        self.try_block_change(aggregate_change)?
    }

    fn try_delete_aggregate(
        &self,
        identity: &Identity,
    ) -> Result<Aggregate, RepositoryError<Identity>> {
        let aggregate_deletion = Self::compose_aggregate_deletion(identity);
        self.try_block_change(aggregate_deletion)?
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stack_domain_driven_design_core::change::Change;
    use stack_domain_driven_design_core::entity::Entity;
    use stack_domain_driven_design_core::identifier::Identifier;
    use stack_domain_driven_design_core::layer::{ApplicationLayer, DomainLayer};
    use stack_domain_driven_design_core::repository::Repository as _;
    use stack_domain_driven_design_core::value_object::ValueObject;
    use std::future::Future;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};
    use tokio::runtime::{Builder, Runtime};

    pub(super) mod fixture {
        use super::*;

        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
        pub(super) struct ProductIdentity {
            identity_index: u32,
        }

        impl Layer for ProductIdentity {
            type Layer = DomainLayer;
        }

        impl ValueObject for ProductIdentity {}

        impl Identifier for ProductIdentity {}

        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
        pub(super) struct Product {
            identity: ProductIdentity,
            entry_count: u64,
        }

        impl Layer for Product {
            type Layer = DomainLayer;
        }

        impl Entity for Product {
            type Identity = ProductIdentity;

            fn identity(&self) -> &Self::Identity {
                &self.identity
            }
        }

        impl AggregateRoot for Product {}

        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
        pub(super) struct ProductEntry;

        impl Layer for ProductEntry {
            type Layer = ApplicationLayer;
        }

        impl Command<Product> for ProductEntry {
            type Outcome = u64;

            fn change_aggregate(self, product: Product) -> Change<Product, Self::Outcome> {
                let entry_count = product.entry_count + 1;
                let entry_product = Product {
                    entry_count,
                    ..product
                };
                Change::from((entry_product, entry_count))
            }
        }

        pub(super) type ProductRepository = Repository<ProductIdentity, Product>;

        pub(super) fn identity_factory(identity_index: u32) -> ProductIdentity {
            ProductIdentity { identity_index }
        }

        pub(super) fn product_factory(identity_index: u32) -> Product {
            let identity = identity_factory(identity_index);
            let entry_count: u64 = 0;
            Product {
                identity,
                entry_count,
            }
        }

        pub(crate) fn runtime_factory() -> Runtime {
            Builder::new_current_thread().build().unwrap()
        }

        pub(super) fn thread_runtime_factory() -> Runtime {
            Builder::new_multi_thread()
                .worker_threads(1)
                .build()
                .unwrap()
        }

        pub(super) fn repository_factory(runtime: &Runtime) -> ProductRepository {
            let repository_future = helper::try_create_repository();
            runtime.block_on(repository_future).unwrap()
        }
    }

    pub(super) mod helper {
        use super::*;

        pub(super) async fn try_create_repository()
        -> Result<fixture::ProductRepository, TryCurrentError> {
            Repository::try_from(())
        }

        pub(crate) async fn try_create_spawner() -> Result<Spawner, TryCurrentError> {
            Spawner::try_from(())
        }

        pub(super) fn poll_future<FutureType: Future>(
            future: FutureType,
        ) -> Poll<FutureType::Output> {
            let waker = Waker::noop();
            let mut context = Context::from_waker(waker);
            let mut future_pin = pin!(future);
            future_pin.as_mut().poll(&mut context)
        }
    }

    #[test]
    fn an_aggregate_added_under_a_free_identity_is_an_insertion_and_is_read_back() {
        let runtime = fixture::runtime_factory();
        let repository = fixture::repository_factory(&runtime);
        let product = fixture::product_factory(1);
        let &identity = product.identity();
        let addition_future = repository.try_add_aggregate(&product);

        let addition = runtime.block_on(addition_future);

        let read_future = repository.try_read_aggregate(&identity);
        let aggregate_outcome = runtime.block_on(read_future);
        let insertion = Addition::Insertion;
        let addition_expectation = Ok(insertion);
        assert_eq!(addition, addition_expectation);
        let aggregate_outcome_expectation = Ok(product);
        assert_eq!(aggregate_outcome, aggregate_outcome_expectation);
    }

    #[test]
    fn repositories_from_a_shared_spawner_keep_their_aggregates_apart() {
        let runtime = fixture::runtime_factory();
        let spawner_future = helper::try_create_spawner();
        let spawner = runtime.block_on(spawner_future).unwrap();
        let first_repository: fixture::ProductRepository = Repository::from(&spawner);
        let last_repository: fixture::ProductRepository = Repository::from(&spawner);
        let product = fixture::product_factory(1);
        let &identity = product.identity();
        let addition_future = first_repository.try_add_aggregate(&product);
        runtime.block_on(addition_future).unwrap();

        let first_read_future = first_repository.try_read_aggregate(&identity);
        let first_aggregate_outcome = runtime.block_on(first_read_future);
        let last_read_future = last_repository.try_read_aggregate(&identity);
        let last_aggregate_outcome = runtime.block_on(last_read_future);

        let first_expectation = Ok(product);
        assert_eq!(first_aggregate_outcome, first_expectation);
        let absence = RepositoryError::Absence { identity };
        let last_expectation = Err(absence);
        assert_eq!(last_aggregate_outcome, last_expectation);
    }

    #[test]
    fn an_aggregate_added_under_an_identity_the_repository_keeps_is_a_collision() {
        let runtime = fixture::runtime_factory();
        let repository = fixture::repository_factory(&runtime);
        let product = fixture::product_factory(1);
        let first_addition_future = repository.try_add_aggregate(&product);
        let first_addition = runtime.block_on(first_addition_future);
        let addition_future = repository.try_add_aggregate(&product);

        let addition = runtime.block_on(addition_future);

        let insertion = Addition::Insertion;
        let collision = Addition::Collision;
        let first_addition_expectation = Ok(insertion);
        assert_eq!(first_addition, first_addition_expectation);
        let addition_expectation = Ok(collision);
        assert_eq!(addition, addition_expectation);
    }

    #[test]
    fn a_repository_reads_the_aggregates_it_keeps_by_their_identities() {
        let runtime = fixture::runtime_factory();
        let repository = fixture::repository_factory(&runtime);
        let product = fixture::product_factory(1);
        let &identity = product.identity();
        let absence_identity = fixture::identity_factory(9);
        let aggregate_save_future = repository.try_save_aggregate(&product);
        let aggregate_save_outcome = runtime.block_on(aggregate_save_future);
        let identities: Identities<fixture::ProductIdentity> =
            [identity, absence_identity].into_iter().collect();
        let read_future = repository.try_read_aggregates(&identities);

        let aggregates = runtime.block_on(read_future);

        let expectation: Aggregates<fixture::Product> = [product].into_iter().collect();
        let aggregate_save_outcome_expectation = Ok(());
        assert_eq!(aggregate_save_outcome, aggregate_save_outcome_expectation);
        let aggregates_expectation = Ok(expectation);
        assert_eq!(aggregates, aggregates_expectation);
    }

    #[test]
    fn a_dispatch_changes_the_aggregate_with_its_identity_and_yields_its_outcome() {
        let runtime = fixture::runtime_factory();
        let repository = fixture::repository_factory(&runtime);
        let product = fixture::product_factory(1);
        let &identity = product.identity();
        let aggregate_save_future = repository.try_save_aggregate(&product);
        let aggregate_save_outcome = runtime.block_on(aggregate_save_future);
        let product_entry = fixture::ProductEntry;
        let dispatch = Dispatch::from((identity, product_entry));
        let change_future = repository.try_change_aggregate(dispatch);

        let change_outcome = runtime.block_on(change_future);

        let entry_count: u64 = 1;
        let aggregate_save_outcome_expectation = Ok(());
        assert_eq!(aggregate_save_outcome, aggregate_save_outcome_expectation);
        let change_outcome_expectation = Ok(entry_count);
        assert_eq!(change_outcome, change_outcome_expectation);
    }

    #[test]
    fn a_dispatch_to_an_identity_the_repository_does_not_keep_is_an_absence() {
        let runtime = fixture::runtime_factory();
        let repository = fixture::repository_factory(&runtime);
        let identity = fixture::identity_factory(9);
        let product_entry = fixture::ProductEntry;
        let dispatch = Dispatch::from((identity, product_entry));
        let change_future = repository.try_change_aggregate(dispatch);

        let change_outcome = runtime.block_on(change_future);

        let absence = RepositoryError::Absence { identity };
        let expectation = Err(absence);
        assert_eq!(change_outcome, expectation);
    }

    #[test]
    fn a_deleted_aggregate_is_yielded_and_kept_no_longer() {
        let runtime = fixture::runtime_factory();
        let repository = fixture::repository_factory(&runtime);
        let product = fixture::product_factory(1);
        let &identity = product.identity();
        let aggregate_save_future = repository.try_save_aggregate(&product);
        let aggregate_save_outcome = runtime.block_on(aggregate_save_future);
        let aggregate_deletion_future = repository.try_delete_aggregate(&identity);

        let aggregate_outcome = runtime.block_on(aggregate_deletion_future);

        let read_future = repository.try_read_aggregate(&identity);
        let aggregate_read = runtime.block_on(read_future);
        let aggregate_absence = RepositoryError::Absence { identity };
        let aggregate_save_outcome_expectation = Ok(());
        assert_eq!(aggregate_save_outcome, aggregate_save_outcome_expectation);
        let aggregate_outcome_expectation = Ok(product);
        assert_eq!(aggregate_outcome, aggregate_outcome_expectation);
        let aggregate_read_expectation = Err(aggregate_absence);
        assert_eq!(aggregate_read, aggregate_read_expectation);
    }

    #[test]
    fn a_synchronous_repository_changes_and_reads_its_aggregates_without_awaiting() {
        let runtime = fixture::thread_runtime_factory();
        let repository = fixture::repository_factory(&runtime);
        let product = fixture::product_factory(1);
        let &identity = product.identity();
        let identities: Identities<fixture::ProductIdentity> = [identity].into_iter().collect();
        let product_entry = fixture::ProductEntry;
        let dispatch = Dispatch::from((identity, product_entry));

        let addition = repository::SynchronousRepository::try_add_aggregate(&repository, &product);
        let aggregate_save_outcome =
            repository::SynchronousRepository::try_save_aggregate(&repository, &product);
        let change_outcome =
            repository::SynchronousRepository::try_change_aggregate(&repository, dispatch);
        let aggregates =
            repository::SynchronousRepository::try_read_aggregates(&repository, &identities);
        let aggregate_read =
            repository::SynchronousRepository::try_read_aggregate(&repository, &identity);
        let aggregate_deletion =
            repository::SynchronousRepository::try_delete_aggregate(&repository, &identity);

        let entry_count: u64 = 1;
        let entry_product = *product_entry.change_aggregate(product).aggregate();
        let expectation: Aggregates<fixture::Product> = [entry_product].into_iter().collect();
        let insertion = Addition::Insertion;
        let addition_expectation = Ok(insertion);
        assert_eq!(addition, addition_expectation);
        let aggregate_save_outcome_expectation = Ok(());
        assert_eq!(aggregate_save_outcome, aggregate_save_outcome_expectation);
        let change_outcome_expectation = Ok(entry_count);
        assert_eq!(change_outcome, change_outcome_expectation);
        let aggregates_expectation = Ok(expectation);
        assert_eq!(aggregates, aggregates_expectation);
        let aggregate_read_expectation = Ok(entry_product);
        assert_eq!(aggregate_read, aggregate_read_expectation);
        let aggregate_deletion_expectation = Ok(entry_product);
        assert_eq!(aggregate_deletion, aggregate_deletion_expectation);
    }

    #[test]
    fn a_repository_ends_its_actor_once_its_last_handle_is_dropped() {
        let runtime = fixture::runtime_factory();
        let repository = fixture::repository_factory(&runtime);
        let repository_copy = repository.clone();
        drop(repository);
        drop(repository_copy);
        let task_future = tokio::task::yield_now();

        runtime.block_on(task_future);

        let task_count = runtime.metrics().num_alive_tasks();
        let expectation: usize = 0;
        assert_eq!(task_count, expectation);
    }

    #[test]
    fn a_synchronous_request_to_a_stopped_actor_is_an_error() {
        let runtime = fixture::runtime_factory();
        let repository = fixture::repository_factory(&runtime);
        drop(runtime);
        let identity = fixture::identity_factory(1);
        let product_entry = fixture::ProductEntry;
        let dispatch = Dispatch::from((identity, product_entry));

        let aggregate_read =
            repository::SynchronousRepository::try_read_aggregate(&repository, &identity);
        let change_outcome =
            repository::SynchronousRepository::try_change_aggregate(&repository, dispatch);
        let aggregate_deletion =
            repository::SynchronousRepository::try_delete_aggregate(&repository, &identity);

        let request_error = Error::Request;
        let repository_error = RepositoryError::from(request_error);
        let expectation = Err(repository_error);
        let change_expectation = Err(repository_error);
        assert_eq!(aggregate_read, expectation);
        assert_eq!(change_outcome, change_expectation);
        assert_eq!(aggregate_deletion, expectation);
    }

    #[test]
    fn a_request_to_an_actor_whose_runtime_stopped_is_an_error() {
        let runtime = fixture::runtime_factory();
        let repository = fixture::repository_factory(&runtime);
        drop(runtime);
        let request_runtime = fixture::runtime_factory();
        let identity = fixture::identity_factory(1);
        let product_entry = fixture::ProductEntry;
        let dispatch = Dispatch::from((identity, product_entry));
        let read_future = repository.try_read_aggregate(&identity);
        let change_future = repository.try_change_aggregate(dispatch);
        let aggregate_deletion_future = repository.try_delete_aggregate(&identity);

        let aggregate_read = request_runtime.block_on(read_future);
        let change_outcome = request_runtime.block_on(change_future);
        let aggregate_deletion = request_runtime.block_on(aggregate_deletion_future);

        let request_error = Error::Request;
        let repository_error = RepositoryError::from(request_error);
        let expectation = Err(repository_error);
        let change_expectation = Err(repository_error);
        assert_eq!(aggregate_read, expectation);
        assert_eq!(change_outcome, change_expectation);
        assert_eq!(aggregate_deletion, expectation);
    }

    #[test]
    fn a_request_whose_requester_stopped_waiting_leaves_the_repository_serving() {
        let runtime = fixture::runtime_factory();
        let repository = fixture::repository_factory(&runtime);
        let identity = fixture::identity_factory(1);
        let request_future = repository.try_read_aggregate(&identity);
        let first_poll = helper::poll_future(request_future);
        let read_future = repository.try_read_aggregate(&identity);

        let aggregate_outcome = runtime.block_on(read_future);

        let aggregate_absence = RepositoryError::Absence { identity };
        let first_poll_expectation = Poll::Pending;
        assert_eq!(first_poll, first_poll_expectation);
        let aggregate_outcome_expectation = Err(aggregate_absence);
        assert_eq!(aggregate_outcome, aggregate_outcome_expectation);
    }

    #[test]
    fn a_repository_without_a_current_runtime_is_an_error() {
        let repository: Result<fixture::ProductRepository, TryCurrentError> =
            Repository::try_from(());

        let formatter_output = repository.unwrap_err().to_string();
        let expectation =
            "there is no reactor running, must be called from the context of a Tokio 1.x runtime";
        assert_eq!(formatter_output, expectation);
    }
}
