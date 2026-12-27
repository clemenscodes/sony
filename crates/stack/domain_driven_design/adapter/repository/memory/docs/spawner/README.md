# The spawner

The spawner starts the task of the actor of a repository on the runtime of its platform: natively the
current runtime of tokio, whose absence is the error of `Repository::try_from(())`, and in the browser
the event loop of the page through `wasm_bindgen_futures::spawn_local`.

It is published as `spawner::Spawner`, because a composition that builds several repositories takes the
runtime once: `Spawner::try_from(())` is the one fallible step, and `Repository::from(&spawner)` builds every
repository from it without an error. `spawn_task` starts the task of an actor of the composition on the same
runtime.
