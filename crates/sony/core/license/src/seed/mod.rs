use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Seed {
    bytes: [u8; Seed::LENGTH],
}

impl Layer for Seed {
    type Layer = DomainLayer;
}

impl ValueObject for Seed {}

impl Seed {
    pub(crate) const LENGTH: usize = 16;

    pub(crate) fn bytes(&self) -> &[u8; Self::LENGTH] {
        &self.bytes
    }
}

impl From<[u8; Seed::LENGTH]> for Seed {
    fn from(bytes: [u8; Seed::LENGTH]) -> Self {
        Self { bytes }
    }
}
