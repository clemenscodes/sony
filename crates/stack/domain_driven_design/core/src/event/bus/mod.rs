use crate::domain::DomainEvent;
use core::future::Future;

pub trait EventBus<Event: DomainEvent> {
    type Error;

    fn try_publish_event(
        &self,
        event: Event,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send;
}
