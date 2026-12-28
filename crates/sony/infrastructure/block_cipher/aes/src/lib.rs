use aes::Aes128;
use aes::cipher::{BlockCipherDecrypt, KeyInit};
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use sony_application::port::block_cipher;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct BlockCipher;

impl Layer for BlockCipher {
    type Layer = InfrastructureLayer;
}

impl Adapter for BlockCipher {}

impl Port for BlockCipher {}

impl DrivenPort for BlockCipher {}

impl From<()> for BlockCipher {
    fn from(_: ()) -> Self {
        Self
    }
}

impl block_cipher::BlockCipher for BlockCipher {
    fn decrypt_block(&self, key: &[u8; 16], block: &[u8; 16]) -> [u8; 16] {
        let cipher = Aes128::new(key.into());
        let mut bytes = *block;
        cipher.decrypt_block((&mut bytes).into());
        bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sony_application::port::block_cipher::BlockCipher as BlockCipherPort;

    #[test]
    fn a_block_yields_the_text_the_standard_states() {
        let block_cipher = BlockCipher::from(());
        let key = [
            0x2B, 0x7E, 0x15, 0x16, 0x28, 0xAE, 0xD2, 0xA6, 0xAB, 0xF7, 0x15, 0x88, 0x09, 0xCF,
            0x4F, 0x3C,
        ];
        let block = [
            0x3A, 0xD7, 0x7B, 0xB4, 0x0D, 0x7A, 0x36, 0x60, 0xA8, 0x9E, 0xCA, 0xF3, 0x24, 0x66,
            0xEF, 0x97,
        ];

        let bytes = block_cipher.decrypt_block(&key, &block);

        let expectation = [
            0x6B, 0xC1, 0xBE, 0xE2, 0x2E, 0x40, 0x9F, 0x96, 0xE9, 0x3D, 0x7E, 0x11, 0x73, 0x93,
            0x17, 0x2A,
        ];
        assert_eq!(bytes, expectation);
    }
}
