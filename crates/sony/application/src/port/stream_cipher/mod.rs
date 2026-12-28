use domain_driven_design_application::port::DrivenPort;

pub trait StreamCipher: DrivenPort {
    fn transform_bytes(&self, key: &[u8; 16], vector: &[u8; 16], bytes: &[u8]) -> Vec<u8>;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod helper {
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};

        #[derive(Clone, Debug)]
        pub(crate) struct StreamCipher;

        impl Layer for StreamCipher {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for StreamCipher {}

        impl Port for StreamCipher {}

        impl DrivenPort for StreamCipher {}

        impl super::super::StreamCipher for StreamCipher {
            fn transform_bytes(&self, key: &[u8; 16], vector: &[u8; 16], bytes: &[u8]) -> Vec<u8> {
                let stream = key.iter().zip(vector).cycle();
                bytes
                    .iter()
                    .zip(stream)
                    .map(|(byte, (key_byte, vector_byte))| byte ^ key_byte ^ vector_byte)
                    .collect()
            }
        }
    }
}
