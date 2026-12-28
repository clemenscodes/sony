use aes::{Aes128, Aes256};
use cbc::Decryptor;
use cbc::cipher::{Array, BlockModeDecrypt, KeyIvInit};
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use sony_application::port::chain_cipher;
use sony_application::port::chain_cipher::ChainKey;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct ChainCipher;

impl Layer for ChainCipher {
    type Layer = InfrastructureLayer;
}

impl Adapter for ChainCipher {}

impl Port for ChainCipher {}

impl DrivenPort for ChainCipher {}

impl From<()> for ChainCipher {
    fn from(_: ()) -> Self {
        Self
    }
}

impl chain_cipher::ChainCipher for ChainCipher {
    fn decrypt_blocks<const BLOCKS: usize>(
        &self,
        key: &ChainKey,
        vector: &[u8; 16],
        blocks: [[u8; 16]; BLOCKS],
    ) -> [[u8; 16]; BLOCKS] {
        let mut text_blocks = blocks.map(Array::from);
        match key {
            ChainKey::SixteenBytes { bytes } => {
                let mut decryptor: Decryptor<Aes128> = Decryptor::new(bytes.into(), vector.into());
                decryptor.decrypt_blocks(&mut text_blocks);
            }
            ChainKey::ThirtyTwoBytes { bytes } => {
                let mut decryptor: Decryptor<Aes256> = Decryptor::new(bytes.into(), vector.into());
                decryptor.decrypt_blocks(&mut text_blocks);
            }
        }
        text_blocks.map(Array::into)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sony_application::port::chain_cipher::ChainCipher as ChainCipherPort;

    mod fixture {
        pub(super) const VECTOR: [u8; 16] = [
            0x00, 0x01, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C, 0x0D,
            0x0E, 0x0F,
        ];

        pub(super) const TEXT: [[u8; 16]; 2] = [
            [
                0x6B, 0xC1, 0xBE, 0xE2, 0x2E, 0x40, 0x9F, 0x96, 0xE9, 0x3D, 0x7E, 0x11, 0x73, 0x93,
                0x17, 0x2A,
            ],
            [
                0xAE, 0x2D, 0x8A, 0x57, 0x1E, 0x03, 0xAC, 0x9C, 0x9E, 0xB7, 0x6F, 0xAC, 0x45, 0xAF,
                0x8E, 0x51,
            ],
        ];
    }

    #[test]
    fn a_chain_under_a_key_of_sixteen_bytes_yields_the_text_the_standard_states() {
        let chain_cipher = ChainCipher::from(());
        let key = ChainKey::from([
            0x2B, 0x7E, 0x15, 0x16, 0x28, 0xAE, 0xD2, 0xA6, 0xAB, 0xF7, 0x15, 0x88, 0x09, 0xCF,
            0x4F, 0x3C,
        ]);
        let blocks = [
            [
                0x76, 0x49, 0xAB, 0xAC, 0x81, 0x19, 0xB2, 0x46, 0xCE, 0xE9, 0x8E, 0x9B, 0x12, 0xE9,
                0x19, 0x7D,
            ],
            [
                0x50, 0x86, 0xCB, 0x9B, 0x50, 0x72, 0x19, 0xEE, 0x95, 0xDB, 0x11, 0x3A, 0x91, 0x76,
                0x78, 0xB2,
            ],
        ];

        let text_blocks = chain_cipher.decrypt_blocks(&key, &fixture::VECTOR, blocks);

        assert_eq!(text_blocks, fixture::TEXT);
    }

    #[test]
    fn a_chain_under_a_key_of_thirty_two_bytes_yields_the_text_the_standard_states() {
        let chain_cipher = ChainCipher::from(());
        let key = ChainKey::from([
            0x60, 0x3D, 0xEB, 0x10, 0x15, 0xCA, 0x71, 0xBE, 0x2B, 0x73, 0xAE, 0xF0, 0x85, 0x7D,
            0x77, 0x81, 0x1F, 0x35, 0x2C, 0x07, 0x3B, 0x61, 0x08, 0xD7, 0x2D, 0x98, 0x10, 0xA3,
            0x09, 0x14, 0xDF, 0xF4,
        ]);
        let blocks = [
            [
                0xF5, 0x8C, 0x4C, 0x04, 0xD6, 0xE5, 0xF1, 0xBA, 0x77, 0x9E, 0xAB, 0xFB, 0x5F, 0x7B,
                0xFB, 0xD6,
            ],
            [
                0x9C, 0xFC, 0x4E, 0x96, 0x7E, 0xDB, 0x80, 0x8D, 0x67, 0x9F, 0x77, 0x7B, 0xC6, 0x70,
                0x2C, 0x7D,
            ],
        ];

        let text_blocks = chain_cipher.decrypt_blocks(&key, &fixture::VECTOR, blocks);

        assert_eq!(text_blocks, fixture::TEXT);
    }
}
