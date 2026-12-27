# stack_domain_driven_design_adapter_repository_memory

The one repository in memory of every family: the adapter that fills the ports `Repository` and
`SynchronousRepository` of `stack_domain_driven_design_core` for the aggregates of one kind, generic over
their identity and the aggregate. Every family keeps its aggregates in it, so no family keeps a copy
of its own. Its adapter is
`Repository<Identity, Aggregate>` in its `lib.rs`, the handle of an actor that keeps the aggregates by
their identities and the receiving end of a bounded channel of requests, and the handle is cloned
freely.

- `Repository::try_from(())` spawns that actor on the runtime of its platform, natively the current
  runtime of tokio and in the browser the event loop of the page, and is an error where the platform has
  no runtime. `Repository::from(&spawner)` spawns it from a `spawner::Spawner` taken once, so a composition
  of several repositories has one fallible step.
- Every request contains a change of the aggregates and the sending end of the channel of its response,
  so the actor changes and answers in one step. A requester that stopped waiting is reported on the
  standard error while the actor keeps serving.
- The asynchronous repository awaits the channels, and the synchronous repository blocks on them from a
  thread outside the runtime of the actor.
- The actor ends when the last handle is dropped.

It belongs to the infrastructure and has the tags `domain_driven_design` and `infrastructure`, so
every family may depend on it. Its tests run on a fixture aggregate of their
own, a product that counts its entries, on runtimes of tokio of one thread.

## The book

- [The request](docs/request/README.md), [the spawner](docs/spawner/README.md) and [the error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
