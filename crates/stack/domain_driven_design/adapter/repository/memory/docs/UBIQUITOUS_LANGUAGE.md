# The ubiquitous language

| Word | What it means |
|---|---|
| Actor | The task that keeps the aggregates of a repository and the receiving end of its requests. |
| Aggregate Addition | The change that adds an aggregate under a free identity. |
| Aggregate Change | A change of the aggregates the actor of a repository keeps, boxed so a request can contain it. |
| Aggregate Deletion | The change that removes an aggregate under its identity. |
| Aggregate Identities | The identities of the aggregates a change reads. |
| Aggregate Identity | The identity of the aggregate a change reads or removes. |
| Aggregate Read | The change that reads an aggregate and leaves it as it is. |
| Aggregate Request | A request to the actor of a repository about its aggregates. |
| Aggregate Save | The change that saves an aggregate under its identity. |
| Aggregates Read | The change that reads the aggregates of a list of identities. |
| Block Change | Send a change of the aggregates to the actor of a repository and block the thread until its response arrives. |
| Compose Aggregate Addition | Compose the change that adds an aggregate under a free identity. |
| Compose Aggregate Change | Compose the change that applies the command of a dispatch to the aggregate of its identity. |
| Compose Aggregate Deletion | Compose the change that removes the aggregate of one identity. |
| Compose Aggregate Read | Compose the change that reads the aggregate of one identity. |
| Compose Aggregate Save | Compose the change that saves an aggregate under its identity. |
| Compose Aggregates Read | Compose the change that reads the aggregates of a list of identities. |
| Maybe Stored Aggregate | The aggregate a repository keeps under an identity, or nothing where it keeps none, before an absence makes the nothing an error. |
| Modify Aggregates | Change the aggregates an actor of a repository keeps and send the outcome back. |
| Repository | The repository in memory of the aggregates of one kind: the handle of an actor that keeps them under their identities. |
| Request | A request to the actor of a repository: a change of its aggregates and the sending end of the channel of its response. |
| Request Capacity | How many requests the channel of a repository buffers before a sender waits. |
| Request Change | Send a change of the aggregates to the actor of a repository and await its response. |
| Request Outcome | The outcome of sending a request to the actor of a repository. |
| Request Receiver | The receiving end of the channel of the requests of a repository, which its actor keeps. |
| Request Sender | The sending end of the channel of the requests of a repository. |
| Response | The outcome the actor of a repository sends back for a request. |
| Response Receiver | The receiving end of the channel of the response to one request. |
| Response Sender | The sending end of the channel of the response to one request. |
| Runtime Handle | The handle of the runtime of tokio the actor of a repository runs on. |
| Spawn Task | Spawn the task of an actor on the runtime of its platform. |
| Spawner | What spawns the task of the actor of a repository on the runtime of its platform. |
| Stack Domain Driven Design Adapter Repository Memory | The crate stack_domain_driven_design_adapter_repository_memory, the one repository in memory of every family. |
| Stored Aggregate | The aggregate a repository keeps under its identity. |
| Task | The task of the actor of a repository. |
| Task Handle | The handle of a spawned task, which the actor drops because the task ends with its last request sender. |
