use core::future::Future;
use stack_domain_driven_design_core::layer::{InfrastructureLayer, Layer};
#[cfg(not(target_arch = "wasm32"))]
use tokio::runtime::Handle;
use tokio::runtime::TryCurrentError;

#[cfg(not(target_arch = "wasm32"))]
#[derive(Clone, Debug)]
pub struct Spawner {
    runtime_handle: Handle,
}

#[cfg(target_arch = "wasm32")]
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Spawner {}

impl Layer for Spawner {
    type Layer = InfrastructureLayer;
}

#[cfg(not(target_arch = "wasm32"))]
impl Spawner {
    pub fn spawn_task<Task>(&self, task: Task)
    where
        Task: Future<Output = ()> + Send + 'static,
    {
        let Self { runtime_handle } = self;
        let task_handle = runtime_handle.spawn(task);
        drop(task_handle);
    }
}

#[cfg(target_arch = "wasm32")]
impl Spawner {
    pub fn spawn_task<Task>(&self, task: Task)
    where
        Task: Future<Output = ()> + 'static,
    {
        wasm_bindgen_futures::spawn_local(task);
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl TryFrom<()> for Spawner {
    type Error = TryCurrentError;

    fn try_from(_: ()) -> Result<Self, Self::Error> {
        let runtime_handle = Handle::try_current()?;
        let spawner = Self { runtime_handle };
        Ok(spawner)
    }
}

#[cfg(target_arch = "wasm32")]
impl TryFrom<()> for Spawner {
    type Error = TryCurrentError;

    fn try_from(_: ()) -> Result<Self, Self::Error> {
        let spawner = Self {};
        Ok(spawner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::fixture;
    use crate::tests::helper;
    use tokio::sync::oneshot;

    #[test]
    fn a_spawner_runs_its_task_on_the_current_runtime() {
        let runtime = fixture::runtime_factory();
        let spawner_future = helper::try_create_spawner();
        let spawner = runtime.block_on(spawner_future).unwrap();
        let (task_sender, task_receiver) = oneshot::channel();
        let outcome: u32 = 7;
        let task = async move {
            task_sender.send(outcome).unwrap();
        };
        spawner.spawn_task(task);

        let task_outcome = runtime.block_on(task_receiver);

        let expectation = Ok(7);
        assert_eq!(task_outcome, expectation);
    }

    #[test]
    fn a_spawner_without_a_current_runtime_is_an_error() {
        let spawner = Spawner::try_from(());

        let formatter_output = spawner.unwrap_err().to_string();
        let expectation =
            "there is no reactor running, must be called from the context of a Tokio 1.x runtime";
        assert_eq!(formatter_output, expectation);
    }
}
