use stack_domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use std::collections::BTreeMap;
use tokio::sync::oneshot;

type AggregateChange<Identity, Aggregate> =
    Box<dyn FnOnce(&mut BTreeMap<Identity, Aggregate>) + Send>;

pub(crate) struct Request<Identity, Aggregate> {
    change: AggregateChange<Identity, Aggregate>,
}

impl<Identity, Aggregate> Layer for Request<Identity, Aggregate> {
    type Layer = InfrastructureLayer;
}

impl<Identity, Aggregate> Request<Identity, Aggregate> {
    pub(crate) fn modify_aggregates(self, aggregates: &mut BTreeMap<Identity, Aggregate>) {
        let Self { change } = self;
        change(aggregates);
    }
}

impl<ChangeType, Outcome, Identity, Aggregate> From<(ChangeType, oneshot::Sender<Outcome>)>
    for Request<Identity, Aggregate>
where
    ChangeType: FnOnce(&mut BTreeMap<Identity, Aggregate>) -> Outcome + Send + 'static,
    Outcome: Send + 'static,
    Identity: 'static,
    Aggregate: 'static,
{
    fn from((change, response_sender): (ChangeType, oneshot::Sender<Outcome>)) -> Self {
        let request_change = move |aggregates: &mut BTreeMap<Identity, Aggregate>| {
            let outcome = change(aggregates);
            let response = response_sender.send(outcome);
            if response.is_err() {
                eprintln!("the aggregate requester stopped waiting for its response");
            }
        };
        let aggregate_change: AggregateChange<Identity, Aggregate> = Box::new(request_change);
        Self {
            change: aggregate_change,
        }
    }
}
