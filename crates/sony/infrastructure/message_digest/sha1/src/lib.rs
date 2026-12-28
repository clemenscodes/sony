use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use sha1::{Digest, Sha1};
use sony_application::port::message_digest;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct MessageDigest;

impl Layer for MessageDigest {
    type Layer = InfrastructureLayer;
}

impl Adapter for MessageDigest {}

impl Port for MessageDigest {}

impl DrivenPort for MessageDigest {}

impl From<()> for MessageDigest {
    fn from(_: ()) -> Self {
        Self
    }
}

impl message_digest::MessageDigest for MessageDigest {
    fn compute_digest(&self, message: &[u8]) -> [u8; 20] {
        Sha1::digest(message).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sony_application::port::message_digest::MessageDigest as MessageDigestPort;

    #[test]
    fn a_message_yields_the_digest_the_standard_states() {
        let message_digest = MessageDigest::from(());

        let digest = message_digest.compute_digest(b"abc");

        let expectation = [
            0xA9, 0x99, 0x3E, 0x36, 0x47, 0x06, 0x81, 0x6A, 0xBA, 0x3E, 0x25, 0x71, 0x78, 0x50,
            0xC2, 0x6C, 0x9C, 0xD0, 0xD8, 0x9D,
        ];
        assert_eq!(digest, expectation);
    }
}
