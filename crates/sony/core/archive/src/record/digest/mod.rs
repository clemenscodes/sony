use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Digest {
    bytes: [u8; Digest::LENGTH],
}

impl Layer for Digest {
    type Layer = DomainLayer;
}

impl ValueObject for Digest {}

impl Digest {
    pub const LENGTH: usize = 16;

    pub(crate) fn bytes(&self) -> &[u8; Self::LENGTH] {
        &self.bytes
    }
}

impl From<[u8; Digest::LENGTH]> for Digest {
    fn from(bytes: [u8; Digest::LENGTH]) -> Self {
        Self { bytes }
    }
}
