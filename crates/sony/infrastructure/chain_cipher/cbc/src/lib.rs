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
    use aes::cipher::{BlockCipherDecrypt, KeyInit};
    use domain_driven_design_application::query::SynchronousQueryHandler;
    use sony_application::executables::Executables;
    use sony_application::executables::adapters::ExecutableAdapters;
    use sony_application::executables::decryption::Decryption;
    use sony_application::port::chain_cipher::ChainCipher as ChainCipherPort;
    use sony_application::port::compression::Compression as _;
    use sony_application::port::{block_cipher, compression, stream_cipher};

    mod fixture {
        use super::*;

        pub(super) fn executables_factory() -> Executables<helper::Adapters> {
            let chain_cipher = ChainCipher::from(());
            Executables::from((
                helper::BlockCipher,
                chain_cipher,
                helper::StreamCipher,
                helper::Compression,
            ))
        }

        pub(super) fn headers_factory() -> Vec<u8> {
            let mut headers = vec![0; 0x70];
            headers[0x0F] = 1;
            headers[0x13] = 2;
            headers[0x26] = 3;
            headers[0x2F] = 0x20;
            headers[0x33] = 2;
            headers[0x43] = 3;
            headers[0x4B] = 1;
            headers[0x4F] = 2;
            headers[0x50..0x60].copy_from_slice(&[0x33; 0x10]);
            headers[0x60..0x70].copy_from_slice(&[0x44; 0x10]);
            headers
        }

        pub(super) fn executable_bytes_factory() -> Vec<u8> {
            let headers = headers_factory()
                .iter()
                .map(|byte| byte ^ 1 ^ 2)
                .collect::<Vec<u8>>();
            let section = helper::Compression.pack_bytes(&[0xAB; 0x20]);
            let mut bytes = vec![0; 0x400];
            bytes[0x000..0x004].copy_from_slice(b"SCE\0");
            bytes[0x009] = 1;
            bytes[0x00E] = 1;
            bytes[0x016..0x018].copy_from_slice(&[1, 0xD0]);
            bytes[0x01E] = 2;
            bytes[0x036] = 2;
            bytes[0x03E..0x040].copy_from_slice(&[2, 0x40]);
            bytes[0x046..0x048].copy_from_slice(&[3, 0x80]);
            bytes[0x07F] = 8;
            bytes[0x160..0x1D0].copy_from_slice(&headers);
            bytes[0x227] = 0x40;
            bytes[0x22F] = 0xC0;
            bytes[0x238..0x23E].copy_from_slice(&[0, 1, 0, 0x10, 0, 2]);
            bytes[0x24F] = 0x80;
            bytes[0x267] = 0x20;
            bytes[0x300..0x320].copy_from_slice(&section);
            bytes
        }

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

    mod helper {
        use super::*;

        #[derive(Clone, Debug)]
        pub(super) struct BlockCipher;

        impl Layer for BlockCipher {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for BlockCipher {}

        impl Port for BlockCipher {}

        impl DrivenPort for BlockCipher {}

        impl block_cipher::BlockCipher for BlockCipher {
            fn decrypt_block(&self, key: &[u8; 16], block: &[u8; 16]) -> [u8; 16] {
                let cipher = Aes128::new(key.into());
                let mut bytes = *block;
                cipher.decrypt_block((&mut bytes).into());
                bytes
            }
        }

        #[derive(Clone, Debug)]
        pub(super) struct StreamCipher;

        impl Layer for StreamCipher {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for StreamCipher {}

        impl Port for StreamCipher {}

        impl DrivenPort for StreamCipher {}

        impl stream_cipher::StreamCipher for StreamCipher {
            fn transform_bytes(&self, key: &[u8; 16], vector: &[u8; 16], bytes: &[u8]) -> Vec<u8> {
                let mask = key[0] ^ vector[0];
                bytes.iter().map(|byte| byte ^ mask).collect()
            }
        }

        #[derive(Clone, Debug)]
        pub(super) struct Compression;

        impl Layer for Compression {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for Compression {}

        impl Port for Compression {}

        impl DrivenPort for Compression {}

        impl compression::Compression for Compression {
            fn pack_bytes(&self, bytes: &[u8]) -> Vec<u8> {
                bytes.to_vec()
            }

            fn try_unpack_bytes(
                &self,
                packing: &[u8],
                _: usize,
            ) -> Result<Vec<u8>, compression::CompressionError> {
                Ok(packing.to_vec())
            }
        }

        #[derive(Clone, Debug)]
        pub(super) struct Adapters;

        impl Layer for Adapters {
            type Layer = InfrastructureLayer;
        }

        impl ExecutableAdapters for Adapters {
            type BlockCipher = BlockCipher;
            type ChainCipher = ChainCipher;
            type StreamCipher = StreamCipher;
            type Compression = Compression;
        }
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

    #[test]
    fn the_information_of_an_executable_is_decrypted_with_and_without_a_free_license() {
        let executables = fixture::executables_factory();
        let mut executable_bytes = fixture::executable_bytes_factory();
        executable_bytes[0x120..0x160].copy_from_slice(&[
            0xDA, 0xA6, 0x69, 0xD0, 0x32, 0x1A, 0x78, 0xCE, 0x4E, 0x82, 0xFC, 0xEC, 0xD5, 0xF5,
            0xF2, 0xAA, 0xCD, 0x90, 0x16, 0xBF, 0xC5, 0x7C, 0xFC, 0xC9, 0x12, 0x8F, 0x23, 0xF9,
            0xFD, 0x85, 0x03, 0xEA, 0x1F, 0xD8, 0x7D, 0x28, 0x7C, 0x98, 0xB5, 0x50, 0x2B, 0xBB,
            0x04, 0x85, 0x71, 0x7A, 0x7C, 0xE4, 0x03, 0xCB, 0x21, 0x15, 0x4B, 0x84, 0xE2, 0x73,
            0x33, 0xEF, 0xDE, 0x9F, 0xF3, 0x11, 0x88, 0x02,
        ]);
        let mut license_bytes = fixture::executable_bytes_factory();
        license_bytes[0x5F] = 0x80;
        license_bytes[0x67] = 0x30;
        license_bytes[0x80..0x88].copy_from_slice(&[0, 0, 0, 3, 0, 0, 0, 0x30]);
        license_bytes[0x90..0x94].copy_from_slice(b"NPD\0");
        license_bytes[0x9B] = 3;
        license_bytes[0x120..0x160].copy_from_slice(&[
            0x92, 0xB1, 0xCB, 0x07, 0x4B, 0x7B, 0xFD, 0x65, 0x9B, 0x29, 0x5C, 0x2D, 0x2F, 0x42,
            0x74, 0x66, 0x63, 0x1E, 0xFC, 0x73, 0x7C, 0xBB, 0xB8, 0x12, 0x3E, 0x68, 0xBC, 0x69,
            0xA9, 0x65, 0x44, 0xD8, 0x35, 0x7F, 0x3A, 0x76, 0x65, 0x06, 0x2E, 0xD1, 0x5C, 0xAC,
            0xBC, 0x1C, 0xC1, 0x9F, 0xCE, 0x86, 0x0F, 0x52, 0x29, 0x16, 0xFD, 0x4F, 0x71, 0x09,
            0x09, 0xEF, 0x2C, 0xB5, 0xAB, 0xE3, 0x4F, 0x14,
        ]);

        let outcomes = [executable_bytes, license_bytes]
            .map(|bytes| executables.resolve_query(Decryption::from(bytes)));

        for outcome in outcomes {
            let executable = outcome.unwrap();
            assert_eq!(executable.len(), 0x200);
            assert_eq!(&executable[0x80..0xA0], &[0xAB ^ 0x33 ^ 0x44; 0x20]);
        }
    }
}
