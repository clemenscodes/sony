use crate::layer::ApplicationLayer;
use crate::layer::Layer;
use core::future::Future;

pub trait CommandHandler<CommandType>: Layer<Layer = ApplicationLayer> {
    type Outcome;

    fn dispatch_command(&self, command: CommandType) -> impl Future<Output = Self::Outcome> + Send;
}
