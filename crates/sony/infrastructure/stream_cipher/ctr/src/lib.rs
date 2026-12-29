use aes::Aes128;
use ctr::Ctr128BE;
use ctr::cipher::{KeyIvInit, StreamCipher as _};
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use sony_application::port::stream_cipher;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct StreamCipher;

impl Layer for StreamCipher {
    type Layer = InfrastructureLayer;
}

impl Adapter for StreamCipher {}

impl Port for StreamCipher {}

impl DrivenPort for StreamCipher {}

impl From<()> for StreamCipher {
    fn from(_: ()) -> Self {
        Self
    }
}

impl stream_cipher::StreamCipher for StreamCipher {
    fn transform_bytes(&self, key: &[u8; 16], vector: &[u8; 16], bytes: &[u8]) -> Vec<u8> {
        let mut stream: Ctr128BE<Aes128> = Ctr128BE::new(key.into(), vector.into());
        let mut stream_bytes = bytes.to_vec();
        stream.apply_keystream(&mut stream_bytes);
        stream_bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain_driven_design_application::query::SynchronousQueryHandler;
    use sony_application::file::File;
    use sony_application::packages::Packages;
    use sony_application::packages::composition::Composition;
    use sony_application::packages::inspection::Inspection;
    use sony_application::port::stream_cipher::StreamCipher as StreamCipherPort;

    #[test]
    fn a_stream_yields_the_bytes_the_standard_states_and_back() {
        let stream_cipher = StreamCipher::from(());
        let key = [
            0x2B, 0x7E, 0x15, 0x16, 0x28, 0xAE, 0xD2, 0xA6, 0xAB, 0xF7, 0x15, 0x88, 0x09, 0xCF,
            0x4F, 0x3C,
        ];
        let vector = [
            0xF0, 0xF1, 0xF2, 0xF3, 0xF4, 0xF5, 0xF6, 0xF7, 0xF8, 0xF9, 0xFA, 0xFB, 0xFC, 0xFD,
            0xFE, 0xFF,
        ];
        let text = [
            0x6B, 0xC1, 0xBE, 0xE2, 0x2E, 0x40, 0x9F, 0x96, 0xE9, 0x3D, 0x7E, 0x11, 0x73, 0x93,
            0x17, 0x2A,
        ];

        let bytes = stream_cipher.transform_bytes(&key, &vector, &text);

        let expectation = [
            0x87, 0x4D, 0x61, 0x91, 0xB6, 0x20, 0xE3, 0x26, 0x1B, 0xEF, 0x68, 0x64, 0x99, 0x0D,
            0xB6, 0xCE,
        ];
        assert_eq!(bytes, expectation);
        assert_eq!(stream_cipher.transform_bytes(&key, &vector, &bytes), text);
    }

    #[test]
    fn a_package_is_encrypted_with_the_key_every_package_shares() {
        let packages = Packages::from(StreamCipher::from(()));
        let files = vec![
            File::from((String::from("one.txt"), vec![1, 2, 3])),
            File::from((String::from("USRDIR/two.bin"), vec![7; 9])),
        ];

        let package = packages
            .resolve_query(Composition::from(files.clone()))
            .unwrap();

        let expectation = [
            0x06, 0xB0, 0x68, 0x5B, 0xA8, 0x5D, 0x3E, 0x92, 0x98, 0x61, 0xD0, 0x79, 0x91, 0x83,
            0x85, 0x1D, 0xC5, 0x45, 0x05, 0xA0, 0x18, 0x18, 0x0E, 0xC5, 0xC1, 0xBC, 0x89, 0x16,
            0x1D, 0x63, 0x92, 0xD1,
        ];
        let ciphertext = package[0x80..0xA0].to_vec();
        let contents = packages.resolve_query(Inspection::from(package)).unwrap();
        let files_copy: Vec<File> = contents.extract_files().collect();
        assert_eq!(ciphertext, expectation);
        assert_eq!(files_copy, files);
    }
}
