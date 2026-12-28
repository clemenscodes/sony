mod error;

pub use error::CompressionError;

use domain_driven_design_application::port::DrivenPort;

pub trait Compression: DrivenPort {
    fn pack_bytes(&self, bytes: &[u8]) -> Vec<u8>;

    fn try_unpack_bytes(&self, packing: &[u8], ceiling: usize)
    -> Result<Vec<u8>, CompressionError>;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod helper {
        use super::super::CompressionError;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};

        #[derive(Clone, Debug)]
        pub(crate) struct Compression;

        impl Layer for Compression {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for Compression {}

        impl Port for Compression {}

        impl DrivenPort for Compression {}

        impl super::super::Compression for Compression {
            fn pack_bytes(&self, bytes: &[u8]) -> Vec<u8> {
                let mut packing = vec![0x78];
                for chunk in bytes.chunk_by(PartialEq::eq) {
                    packing.push(chunk[0]);
                    packing.extend(chunk.len().to_be_bytes());
                }
                packing
            }

            fn try_unpack_bytes(
                &self,
                packing: &[u8],
                ceiling: usize,
            ) -> Result<Vec<u8>, CompressionError> {
                let byte_count = packing.len();
                let mut bytes = Vec::new();
                for chunk in packing[1..].chunks(9) {
                    let length_bytes = chunk[1..].try_into();
                    let length_bytes = length_bytes
                        .or(Err(CompressionError::Packing { byte_count }))?;
                    let length = usize::from_be_bytes(length_bytes);
                    bytes.resize(bytes.len() + length, chunk[0]);
                }
                match bytes.len() > ceiling {
                    true => Err(CompressionError::Packing { byte_count }),
                    false => Ok(bytes),
                }
            }
        }
    }
}
