use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Digest {
    bytes: [u8; Digest::LENGTH],
}

impl Layer for Digest {
    type Layer = DomainLayer;
}

impl ValueObject for Digest {}

impl Digest {
    pub const LENGTH: usize = 20;

    pub(crate) fn compute_checksum(&self) -> u32 {
        let [first_byte, second_byte, third_byte, fourth_byte, ..] = self.bytes;
        u32::from_le_bytes([first_byte, second_byte, third_byte, fourth_byte])
    }
}

impl From<[u8; Digest::LENGTH]> for Digest {
    fn from(bytes: [u8; Digest::LENGTH]) -> Self {
        Self { bytes }
    }
}
