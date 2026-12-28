use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_name::Name;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Message {
    bytes: Vec<u8>,
}

impl Layer for Message {
    type Layer = DomainLayer;
}

impl ValueObject for Message {}

impl Message {
    const SUFFIX: [u8; 16] = [
        0x67, 0x59, 0x65, 0x99, 0x04, 0x25, 0x04, 0x90, 0x56, 0x64, 0x27, 0x49, 0x94, 0x89, 0x74,
        0x1A,
    ];

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl From<&Name> for Message {
    fn from(name: &Name) -> Self {
        let bytes = [name.text().as_bytes(), &Self::SUFFIX].concat();
        Self { bytes }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_message_is_the_name_and_the_suffix() {
        let name = Name::try_from("sendto").unwrap();

        let message = Message::from(&name);

        assert_eq!(&message.bytes()[..6], b"sendto");
        assert_eq!(&message.bytes()[6..], &Message::SUFFIX);
    }
}
