use crate::port::block_cipher::BlockCipher;
use crate::port::chain_cipher::ChainCipher;
use crate::port::compression::Compression;
use crate::port::stream_cipher::StreamCipher;

pub trait ExecutableAdapters {
    type BlockCipher: BlockCipher;
    type ChainCipher: ChainCipher;
    type StreamCipher: StreamCipher;
    type Compression: Compression;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod helper {
        use crate::executables::adapters::ExecutableAdapters;
        use crate::port::{block_cipher, chain_cipher, compression, stream_cipher};
        use domain_driven_design_application::layer::{ApplicationLayer, Layer};

        #[derive(Clone, Debug)]
        pub(crate) struct Adapters;

        impl Layer for Adapters {
            type Layer = ApplicationLayer;
        }

        impl ExecutableAdapters for Adapters {
            type BlockCipher = block_cipher::tests::helper::BlockCipher;
            type ChainCipher = chain_cipher::tests::helper::ChainCipher;
            type StreamCipher = stream_cipher::tests::helper::StreamCipher;
            type Compression = compression::tests::helper::Compression;
        }
    }
}
