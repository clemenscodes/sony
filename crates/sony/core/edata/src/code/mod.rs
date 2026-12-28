use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct AuthenticationCode {
    bytes: [u8; AuthenticationCode::LENGTH],
}

impl Layer for AuthenticationCode {
    type Layer = DomainLayer;
}

impl ValueObject for AuthenticationCode {}

impl AuthenticationCode {
    pub(crate) const LENGTH: usize = 16;
}

impl From<[u8; AuthenticationCode::LENGTH]> for AuthenticationCode {
    fn from(bytes: [u8; AuthenticationCode::LENGTH]) -> Self {
        Self { bytes }
    }
}
