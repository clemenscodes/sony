use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use md5::{Digest, Md5};
use sony_application::port::path_digest;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct PathDigest;

impl Layer for PathDigest {
    type Layer = InfrastructureLayer;
}

impl Adapter for PathDigest {}

impl Port for PathDigest {}

impl DrivenPort for PathDigest {}

impl From<()> for PathDigest {
    fn from(_: ()) -> Self {
        Self
    }
}

impl path_digest::PathDigest for PathDigest {
    fn compute_digest(&self, path: &str) -> [u8; 16] {
        Md5::digest(path).into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sony_application::port::path_digest::PathDigest as PathDigestPort;

    #[test]
    fn a_path_yields_the_digest_the_standard_states() {
        let path_digest = PathDigest::from(());

        let digest = path_digest.compute_digest("abc");

        let expectation = [
            0x90, 0x01, 0x50, 0x98, 0x3C, 0xD2, 0x4F, 0xB0, 0xD6, 0x96, 0x3F, 0x7D, 0x28, 0xE1,
            0x7F, 0x72,
        ];
        assert_eq!(digest, expectation);
    }

    #[test]
    fn the_digest_of_a_path_covers_its_directories() {
        let path_digest = PathDigest::from(());

        let digests = ["net-patch9.bin", "build/main/two.pak"]
            .map(|path| path_digest.compute_digest(path));

        let expectations = [
            [
                0x1A, 0xA7, 0xB2, 0x3F, 0xF5, 0x4B, 0xF5, 0x08, 0xC1, 0xD8, 0x6E, 0xAA, 0x35, 0x34,
                0x0A, 0x14,
            ],
            [
                0x9D, 0xB1, 0xA8, 0x56, 0xF9, 0x4E, 0xF9, 0x44, 0xF1, 0x21, 0x74, 0x0F, 0x94, 0x2E,
                0x79, 0x36,
            ],
        ];
        assert_eq!(digests, expectations);
    }
}
