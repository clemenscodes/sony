use domain_driven_design_application::port::DrivenPort;

pub trait BlockCipher: DrivenPort {
    fn decrypt_block(&self, key: &[u8; 16], block: &[u8; 16]) -> [u8; 16];
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod helper {
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};

        #[derive(Clone, Debug)]
        pub(crate) struct BlockCipher;

        impl Layer for BlockCipher {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for BlockCipher {}

        impl Port for BlockCipher {}

        impl DrivenPort for BlockCipher {}

        impl super::super::BlockCipher for BlockCipher {
            fn decrypt_block(&self, key: &[u8; 16], block: &[u8; 16]) -> [u8; 16] {
                let mut bytes = *block;
                for (byte, key_byte) in bytes.iter_mut().zip(key) {
                    *byte ^= key_byte;
                }
                bytes
            }
        }
    }
}
