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
}
