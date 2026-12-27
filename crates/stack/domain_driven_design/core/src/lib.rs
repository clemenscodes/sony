#![no_std]

extern crate alloc;

pub mod adapter;
pub mod aggregate_root;
pub mod anti_corruption_layer;
pub mod application_service;
pub mod bounded_context;
pub mod change;
pub mod command;
pub mod dispatch;
pub mod domain;
pub mod entity;
pub mod event;
pub mod factory;
pub mod identifier;
pub mod layer;
pub mod model;
pub mod policy;
pub mod port;
pub mod presentation;
pub mod projection;
pub mod query;
pub mod read_model;
pub mod repository;
pub mod saga;
pub mod service;
pub mod shared_kernel;
pub mod specification;
pub mod value_object;
pub mod view;
pub mod work_unit;

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod fixture {
        use crate::adapter::Adapter;
        use crate::aggregate_root::AggregateRoot;
        use crate::command::Command;
        use crate::dispatch::Dispatch;
        use crate::entity::Entity;
        use crate::identifier::Identifier;
        use crate::layer::DomainLayer;
        use crate::layer::InfrastructureLayer;
        use crate::layer::Layer;
        use crate::repository::Addition;
        use crate::repository::Aggregates;
        use crate::repository::Error as RepositoryError;
        use crate::repository::Identities;
        use crate::repository::Repository;
        use crate::repository::SynchronousRepository;
        use crate::specification::CandidateDecision;
        use crate::specification::Specification;
        use crate::value_object::ValueObject;
        use core::fmt;

        pub(crate) mod repository {
            use crate::adapter::Adapter;
            use crate::dispatch::Dispatch;
            use crate::entity::Entity;
            use crate::layer::InfrastructureLayer;
            use crate::layer::Layer;
            use crate::repository::Addition;
            use crate::repository::Aggregates;
            use crate::repository::Error as RepositoryError;
            use crate::repository::Identities;
            use crate::repository::SynchronousRepository;
            use crate::tests::fixture::Aggregate;
            use crate::tests::fixture::Identity;
            extern crate std;

            use alloc::boxed::Box;
            use alloc::collections::BTreeMap;
            use core::fmt;
            use std::eprintln;
            use std::thread;
            use tokio::runtime::Builder;
            use tokio::sync::mpsc;
            use tokio::sync::mpsc::error::SendError;
            use tokio::sync::oneshot;
            use tokio::sync::oneshot::error::RecvError;

            type AggregateMap = BTreeMap<Identity, Aggregate>;

            #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
            pub(crate) enum Error {
                Sender,
                Receiver,
            }

            impl Layer for Error {
                type Layer = InfrastructureLayer;
            }

            impl fmt::Display for Error {
                fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                    match self {
                        Self::Sender => {
                            write!(formatter, "the request cannot reach the repository actor")
                        }
                        Self::Receiver => {
                            write!(
                                formatter,
                                "the repository actor stopped before it responded"
                            )
                        }
                    }
                }
            }

            impl core::error::Error for Error {}

            impl From<SendError<Command>> for Error {
                fn from(_: SendError<Command>) -> Self {
                    Self::Sender
                }
            }

            impl From<RecvError> for Error {
                fn from(_: RecvError) -> Self {
                    Self::Receiver
                }
            }

            pub(crate) struct Command {
                change: Box<dyn FnOnce(&mut AggregateMap) + Send>,
            }

            impl Layer for Command {
                type Layer = InfrastructureLayer;
            }

            impl<ChangeType, Outcome> From<(ChangeType, oneshot::Sender<Outcome>)> for Command
            where
                ChangeType: FnOnce(&mut AggregateMap) -> Outcome + Send + 'static,
                Outcome: Send + 'static,
            {
                fn from(
                    (aggregate_change, oneshot_sender): (ChangeType, oneshot::Sender<Outcome>),
                ) -> Self {
                    let command_change = move |aggregates: &mut AggregateMap| {
                        let outcome = aggregate_change(aggregates);
                        match oneshot_sender.send(outcome) {
                            Ok(()) => {}
                            Err(..) => {
                                eprintln!("the requester stopped waiting for its response");
                            }
                        }
                    };
                    let change = Box::new(command_change);
                    Self { change }
                }
            }

            #[derive(Clone, Debug)]
            pub(crate) struct Repository {
                sender: mpsc::Sender<Command>,
            }

            impl Repository {
                async fn try_dispatch_command<ChangeType, Outcome>(
                    &self,
                    change: ChangeType,
                ) -> Result<Outcome, Error>
                where
                    ChangeType: FnOnce(&mut AggregateMap) -> Outcome + Send + 'static,
                    Outcome: Send + 'static,
                {
                    let Self { sender } = self;
                    let (oneshot_sender, oneshot_receiver) = oneshot::channel();
                    let command = Command::from((change, oneshot_sender));
                    sender.send(command).await?;
                    let outcome = oneshot_receiver.await?;
                    Ok(outcome)
                }

                fn try_block_on_command<ChangeType, Outcome>(
                    &self,
                    change: ChangeType,
                ) -> Result<Outcome, Error>
                where
                    ChangeType: FnOnce(&mut AggregateMap) -> Outcome + Send + 'static,
                    Outcome: Send + 'static,
                {
                    let Self { sender } = self;
                    let (oneshot_sender, oneshot_receiver) = oneshot::channel();
                    let command = Command::from((change, oneshot_sender));
                    sender.blocking_send(command)?;
                    let outcome = oneshot_receiver.blocking_recv()?;
                    Ok(outcome)
                }
            }

            impl FromIterator<Aggregate> for Repository {
                fn from_iter<AggregatesType: IntoIterator<Item = Aggregate>>(
                    aggregate_sequence: AggregatesType,
                ) -> Self {
                    let mut aggregates = AggregateMap::new();
                    for aggregate in aggregate_sequence {
                        let identity = *aggregate.identity();
                        aggregates.insert(identity, aggregate);
                    }
                    let capacity: usize = 8;
                    let (sender, mut receiver) = mpsc::channel(capacity);
                    let future = async move {
                        while let Some(command) = receiver.recv().await {
                            let Command { change } = command;
                            change(&mut aggregates);
                        }
                    };
                    let runtime = Builder::new_current_thread().build().unwrap();
                    let runtime_thread = move || runtime.block_on(future);
                    thread::spawn(runtime_thread);
                    Self { sender }
                }
            }

            impl Default for Repository {
                fn default() -> Self {
                    let aggregate_sequence: [Aggregate; 0] = [];
                    Self::from_iter(aggregate_sequence)
                }
            }

            impl Layer for Repository {
                type Layer = InfrastructureLayer;
            }

            impl Adapter for Repository {}

            impl SynchronousRepository<Aggregate> for Repository {
                type Error = Error;

                fn try_read_aggregate(
                    &self,
                    &identity: &Identity,
                ) -> Result<Aggregate, RepositoryError<Identity, Self::Error>> {
                    let aggregate_change = move |aggregates: &mut AggregateMap| {
                        aggregates
                            .get(&identity)
                            .copied()
                            .ok_or(RepositoryError::Absence { identity })
                    };
                    self.try_block_on_command(aggregate_change)?
                }

                fn try_read_aggregates(
                    &self,
                    identities: &Identities<Identity>,
                ) -> Result<Aggregates<Aggregate>, Self::Error> {
                    let aggregate_identities = identities.clone();
                    let aggregate_change = move |aggregates: &mut AggregateMap| {
                        let repository_aggregate =
                            |identity: &Identity| aggregates.get(identity).copied();
                        aggregate_identities
                            .into_iter()
                            .filter_map(repository_aggregate)
                            .collect()
                    };
                    self.try_block_on_command(aggregate_change)
                }

                fn try_add_aggregate(
                    &self,
                    &aggregate: &Aggregate,
                ) -> Result<Addition, Self::Error> {
                    let aggregate_change = move |aggregates: &mut AggregateMap| {
                        let identity = *aggregate.identity();
                        match aggregates.get(&identity) {
                            Some(..) => Addition::Collision,
                            None => {
                                aggregates.insert(identity, aggregate);
                                Addition::Insertion
                            }
                        }
                    };
                    self.try_block_on_command(aggregate_change)
                }

                fn try_save_aggregate(&self, &aggregate: &Aggregate) -> Result<(), Self::Error> {
                    let aggregate_change = move |aggregates: &mut AggregateMap| {
                        let identity = *aggregate.identity();
                        aggregates.insert(identity, aggregate);
                    };
                    self.try_block_on_command(aggregate_change)
                }

                fn try_change_aggregate<CommandType>(
                    &self,
                    dispatch: Dispatch<Identity, CommandType>,
                ) -> Result<CommandType::Outcome, RepositoryError<Identity, Self::Error>>
                where
                    CommandType: crate::command::Command<Aggregate> + Send + 'static,
                    CommandType::Outcome: Send + 'static,
                {
                    let aggregate_change = move |aggregates: &mut AggregateMap| {
                        let identity = dispatch.identity();
                        match aggregates.get(&identity).copied() {
                            Some(aggregate) => {
                                let command = dispatch.command();
                                let change = command.change_aggregate(aggregate);
                                let &change_aggregate = change.aggregate();
                                let outcome = change.outcome();
                                aggregates.insert(identity, change_aggregate);
                                Ok(outcome)
                            }
                            None => Err(RepositoryError::Absence { identity }),
                        }
                    };
                    self.try_block_on_command(aggregate_change)?
                }

                fn try_delete_aggregate(
                    &self,
                    &identity: &Identity,
                ) -> Result<Aggregate, RepositoryError<Identity, Self::Error>> {
                    let aggregate_change = move |aggregates: &mut AggregateMap| {
                        aggregates
                            .remove(&identity)
                            .ok_or(RepositoryError::Absence { identity })
                    };
                    self.try_block_on_command(aggregate_change)?
                }
            }

            impl crate::repository::Repository<Aggregate> for Repository {
                type Error = Error;

                async fn try_read_aggregate(
                    &self,
                    &identity: &Identity,
                ) -> Result<Aggregate, RepositoryError<Identity, Self::Error>> {
                    let aggregate_change = move |aggregates: &mut AggregateMap| {
                        aggregates
                            .get(&identity)
                            .copied()
                            .ok_or(RepositoryError::Absence { identity })
                    };
                    self.try_dispatch_command(aggregate_change).await?
                }

                async fn try_read_aggregates(
                    &self,
                    identities: &Identities<Identity>,
                ) -> Result<Aggregates<Aggregate>, Self::Error> {
                    let aggregate_identities = identities.clone();
                    let aggregate_change = move |aggregates: &mut AggregateMap| {
                        let repository_aggregate =
                            |identity: &Identity| aggregates.get(identity).copied();
                        aggregate_identities
                            .into_iter()
                            .filter_map(repository_aggregate)
                            .collect()
                    };
                    self.try_dispatch_command(aggregate_change).await
                }

                async fn try_add_aggregate(
                    &self,
                    &aggregate: &Aggregate,
                ) -> Result<Addition, Self::Error> {
                    let aggregate_change = move |aggregates: &mut AggregateMap| {
                        let identity = *aggregate.identity();
                        match aggregates.get(&identity) {
                            Some(..) => Addition::Collision,
                            None => {
                                aggregates.insert(identity, aggregate);
                                Addition::Insertion
                            }
                        }
                    };
                    self.try_dispatch_command(aggregate_change).await
                }

                async fn try_save_aggregate(
                    &self,
                    &aggregate: &Aggregate,
                ) -> Result<(), Self::Error> {
                    let aggregate_change = move |aggregates: &mut AggregateMap| {
                        let identity = *aggregate.identity();
                        aggregates.insert(identity, aggregate);
                    };
                    self.try_dispatch_command(aggregate_change).await
                }

                async fn try_change_aggregate<CommandType>(
                    &self,
                    dispatch: Dispatch<Identity, CommandType>,
                ) -> Result<CommandType::Outcome, RepositoryError<Identity, Self::Error>>
                where
                    CommandType: crate::command::Command<Aggregate> + Send + 'static,
                    CommandType::Outcome: Send + 'static,
                {
                    let aggregate_change = move |aggregates: &mut AggregateMap| {
                        let identity = dispatch.identity();
                        match aggregates.get(&identity).copied() {
                            Some(aggregate) => {
                                let command = dispatch.command();
                                let change = command.change_aggregate(aggregate);
                                let &change_aggregate = change.aggregate();
                                let outcome = change.outcome();
                                aggregates.insert(identity, change_aggregate);
                                Ok(outcome)
                            }
                            None => Err(RepositoryError::Absence { identity }),
                        }
                    };
                    self.try_dispatch_command(aggregate_change).await?
                }

                async fn try_delete_aggregate(
                    &self,
                    &identity: &Identity,
                ) -> Result<Aggregate, RepositoryError<Identity, Self::Error>> {
                    let aggregate_change = move |aggregates: &mut AggregateMap| {
                        aggregates
                            .remove(&identity)
                            .ok_or(RepositoryError::Absence { identity })
                    };
                    self.try_dispatch_command(aggregate_change).await?
                }
            }
        }

        pub(crate) mod service {
            use crate::application_service::ApplicationService;
            use crate::change::Change;
            use crate::entity::Entity;
            use crate::layer::ApplicationLayer;
            use crate::layer::Layer;
            use crate::repository::Repository;
            use crate::repository::SynchronousRepository;
            use crate::tests::fixture::Aggregate;

            #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
            pub(crate) struct Command;

            impl Layer for Command {
                type Layer = ApplicationLayer;
            }

            impl crate::command::Command<Aggregate> for Command {
                type Outcome = u32;

                fn change_aggregate(
                    self,
                    repository_aggregate: Aggregate,
                ) -> Change<Aggregate, u32> {
                    let identity = *repository_aggregate.identity();
                    let value_object = repository_aggregate.value_object() + 1;
                    let aggregate = Aggregate::from((identity, value_object));
                    Change::from((aggregate, value_object))
                }
            }

            #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
            pub(crate) struct Service<RepositoryType> {
                repository: RepositoryType,
            }

            impl<RepositoryType> From<RepositoryType> for Service<RepositoryType> {
                fn from(repository: RepositoryType) -> Self {
                    Self { repository }
                }
            }

            impl<RepositoryType> Layer for Service<RepositoryType> {
                type Layer = ApplicationLayer;
            }

            impl<RepositoryType> ApplicationService for Service<RepositoryType> {}

            impl<RepositoryType: Repository<Aggregate>> crate::service::Service<Aggregate>
                for Service<RepositoryType>
            {
                type Repository = RepositoryType;

                fn repository(&self) -> &Self::Repository {
                    match self {
                        Self { repository } => repository,
                    }
                }
            }

            #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
            pub(crate) struct SynchronousService<RepositoryType> {
                repository: RepositoryType,
            }

            impl<RepositoryType> From<RepositoryType> for SynchronousService<RepositoryType> {
                fn from(repository: RepositoryType) -> Self {
                    Self { repository }
                }
            }

            impl<RepositoryType> Layer for SynchronousService<RepositoryType> {
                type Layer = ApplicationLayer;
            }

            impl<RepositoryType> ApplicationService for SynchronousService<RepositoryType> {}

            impl<RepositoryType: SynchronousRepository<Aggregate>>
                crate::service::SynchronousService<Aggregate>
                for SynchronousService<RepositoryType>
            {
                type Repository = RepositoryType;

                fn repository(&self) -> &Self::Repository {
                    match self {
                        Self { repository } => repository,
                    }
                }
            }
        }

        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
        pub(crate) struct Identity {
            identifier: u32,
        }

        impl From<u32> for Identity {
            fn from(identifier: u32) -> Self {
                Self { identifier }
            }
        }

        impl Layer for Identity {
            type Layer = DomainLayer;
        }

        impl ValueObject for Identity {}

        impl Identifier for Identity {}

        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
        pub(crate) struct Aggregate {
            identity: Identity,
            value_object: u32,
        }

        impl From<Identity> for Aggregate {
            fn from(identity: Identity) -> Self {
                let value_object: u32 = 0;
                Self {
                    identity,
                    value_object,
                }
            }
        }

        impl From<(Identity, u32)> for Aggregate {
            fn from((identity, value_object): (Identity, u32)) -> Self {
                Self {
                    identity,
                    value_object,
                }
            }
        }

        impl Aggregate {
            pub(crate) fn value_object(&self) -> u32 {
                self.value_object
            }
        }

        impl Layer for Aggregate {
            type Layer = DomainLayer;
        }

        impl Entity for Aggregate {
            type Identity = Identity;

            fn identity(&self) -> &Self::Identity {
                &self.identity
            }
        }

        impl AggregateRoot for Aggregate {}

        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
        pub(crate) struct Error;

        impl Layer for Error {
            type Layer = InfrastructureLayer;
        }

        impl fmt::Display for Error {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(formatter, "the repository rejects every request")
            }
        }

        impl core::error::Error for Error {}

        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
        pub(crate) struct ErrorRepository;

        impl Layer for ErrorRepository {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for ErrorRepository {}

        impl SynchronousRepository<Aggregate> for ErrorRepository {
            type Error = Error;

            fn try_read_aggregate(
                &self,
                _: &Identity,
            ) -> Result<Aggregate, RepositoryError<Identity, Self::Error>> {
                let error = Error;
                Err(RepositoryError::from(error))
            }

            fn try_read_aggregates(
                &self,
                _: &Identities<Identity>,
            ) -> Result<Aggregates<Aggregate>, Self::Error> {
                let error = Error;
                Err(error)
            }

            fn try_add_aggregate(&self, _: &Aggregate) -> Result<Addition, Self::Error> {
                let error = Error;
                Err(error)
            }

            fn try_save_aggregate(&self, _: &Aggregate) -> Result<(), Self::Error> {
                let error = Error;
                Err(error)
            }

            fn try_change_aggregate<CommandType>(
                &self,
                _: Dispatch<Identity, CommandType>,
            ) -> Result<CommandType::Outcome, RepositoryError<Identity, Self::Error>>
            where
                CommandType: Command<Aggregate> + Send + 'static,
                CommandType::Outcome: Send + 'static,
            {
                let error = Error;
                Err(RepositoryError::from(error))
            }

            fn try_delete_aggregate(
                &self,
                _: &Identity,
            ) -> Result<Aggregate, RepositoryError<Identity, Self::Error>> {
                let error = Error;
                Err(RepositoryError::from(error))
            }
        }

        impl Repository<Aggregate> for ErrorRepository {
            type Error = Error;

            async fn try_read_aggregate(
                &self,
                _: &Identity,
            ) -> Result<Aggregate, RepositoryError<Identity, Self::Error>> {
                let error = Error;
                Err(RepositoryError::from(error))
            }

            async fn try_read_aggregates(
                &self,
                _: &Identities<Identity>,
            ) -> Result<Aggregates<Aggregate>, Self::Error> {
                let error = Error;
                Err(error)
            }

            async fn try_add_aggregate(&self, _: &Aggregate) -> Result<Addition, Self::Error> {
                let error = Error;
                Err(error)
            }

            async fn try_save_aggregate(&self, _: &Aggregate) -> Result<(), Self::Error> {
                let error = Error;
                Err(error)
            }

            async fn try_change_aggregate<CommandType>(
                &self,
                _: Dispatch<Identity, CommandType>,
            ) -> Result<CommandType::Outcome, RepositoryError<Identity, Self::Error>>
            where
                CommandType: Command<Aggregate> + Send + 'static,
                CommandType::Outcome: Send + 'static,
            {
                let error = Error;
                Err(RepositoryError::from(error))
            }

            async fn try_delete_aggregate(
                &self,
                _: &Identity,
            ) -> Result<Aggregate, RepositoryError<Identity, Self::Error>> {
                let error = Error;
                Err(RepositoryError::from(error))
            }
        }

        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
        pub(crate) struct Acceptance;

        impl Layer for Acceptance {
            type Layer = DomainLayer;
        }

        impl Specification<u32> for Acceptance {
            fn decide_acceptance(&self, _: &u32) -> CandidateDecision {
                CandidateDecision::Acceptance
            }
        }

        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
        pub(crate) struct Rejection;

        impl Layer for Rejection {
            type Layer = DomainLayer;
        }

        impl Specification<u32> for Rejection {
            fn decide_acceptance(&self, _: &u32) -> CandidateDecision {
                CandidateDecision::Rejection
            }
        }

        #[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
        pub(crate) struct DomainEvent;

        impl Layer for DomainEvent {
            type Layer = DomainLayer;
        }
    }

    pub(crate) mod helper {
        use alloc::boxed::Box;
        use core::array;
        use core::future::Future;
        use core::iter;
        use core::pin::pin;
        use core::task::Context;
        use core::task::Poll;
        use core::task::Waker;

        pub(crate) fn poll_future<FutureType: Future>(future: FutureType) -> FutureType::Output {
            let waker = Waker::noop();
            let mut context = Context::from_waker(waker);
            let mut pin = pin!(future);
            loop {
                if let Poll::Ready(output) = pin.as_mut().poll(&mut context) {
                    return output;
                }
            }
        }

        pub(crate) fn poll_futures<FutureType: Future, const COUNT: usize>(
            futures: [FutureType; COUNT],
        ) -> [FutureType::Output; COUNT] {
            let waker = Waker::noop();
            let mut context = Context::from_waker(waker);
            let mut pins = futures.map(Box::pin);
            let mut outputs: [Option<FutureType::Output>; COUNT] = array::from_fn(|_| None);
            while outputs.iter().any(Option::is_none) {
                for (pin, output) in iter::zip(&mut pins, &mut outputs) {
                    if output.is_none() {
                        let poll = pin.as_mut().poll(&mut context);
                        if let Poll::Ready(ready_output) = poll {
                            *output = Some(ready_output);
                        }
                    }
                }
            }
            outputs.map(Option::unwrap)
        }
    }
}
