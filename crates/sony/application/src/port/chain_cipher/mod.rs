mod key;

pub use key::ChainKey;

use domain_driven_design_application::port::DrivenPort;

pub trait ChainCipher: DrivenPort {
    fn decrypt_blocks<const BLOCKS: usize>(
        &self,
        key: &ChainKey,
        vector: &[u8; 16],
        blocks: [[u8; 16]; BLOCKS],
    ) -> [[u8; 16]; BLOCKS];
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod helper {
        use super::super::ChainKey;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};

        #[derive(Clone, Debug)]
        pub(crate) struct ChainCipher;

        impl Layer for ChainCipher {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for ChainCipher {}

        impl Port for ChainCipher {}

        impl DrivenPort for ChainCipher {}

        impl super::super::ChainCipher for ChainCipher {
            fn decrypt_blocks<const BLOCKS: usize>(
                &self,
                key: &ChainKey,
                vector: &[u8; 16],
                blocks: [[u8; 16]; BLOCKS],
            ) -> [[u8; 16]; BLOCKS] {
                let key_bytes = match key {
                    ChainKey::SixteenBytes { bytes } => bytes.as_slice(),
                    ChainKey::ThirtyTwoBytes { bytes } => bytes.as_slice(),
                };
                blocks.map(|block| {
                    let mut bytes = block;
                    for (index, byte) in bytes.iter_mut().enumerate() {
                        *byte ^= key_bytes[index] ^ vector[index];
                    }
                    bytes
                })
            }
        }
    }
}
