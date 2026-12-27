use crate::request::Request;
use stack_domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use std::error;
use std::fmt;
use tokio::sync::mpsc::error::SendError;
use tokio::sync::oneshot::error::RecvError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Error {
    Request,
    Response,
}

impl Layer for Error {
    type Layer = InfrastructureLayer;
}

impl<Identity, Aggregate> From<SendError<Request<Identity, Aggregate>>> for Error {
    fn from(_: SendError<Request<Identity, Aggregate>>) -> Self {
        Self::Request
    }
}

impl From<RecvError> for Error {
    fn from(_: RecvError) -> Self {
        Self::Response
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Request => write!(
                formatter,
                "cannot reach the aggregate actor: it has stopped"
            ),
            Self::Response => write!(formatter, "the aggregate actor stopped before it responded"),
        }
    }
}

impl error::Error for Error {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use tokio::sync::oneshot;

    #[test]
    fn a_request_that_cannot_reach_the_actor_is_an_error() {
        let (response_sender, _) = oneshot::channel();
        let change = |_: &mut BTreeMap<u32, u32>| {};
        let request = Request::from((change, response_sender));
        let send_error = SendError(request);

        let error = Error::from(send_error);

        let formatter_output = error.to_string();
        let expectation = "cannot reach the aggregate actor: it has stopped";
        assert_eq!(formatter_output, expectation);
    }

    #[test]
    fn a_response_the_actor_never_sends_is_an_error() {
        let (response_sender, response_receiver) = oneshot::channel();
        drop(response_sender);
        let response: Result<(), RecvError> = response_receiver.blocking_recv();
        let response_error = response.unwrap_err();

        let error = Error::from(response_error);

        let formatter_output = error.to_string();
        let expectation = "the aggregate actor stopped before it responded";
        assert_eq!(formatter_output, expectation);
    }
}
