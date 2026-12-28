use domain_driven_design_application::port::DrivenPort;

pub trait MessageDigest: DrivenPort {
    fn compute_digest(&self, message: &[u8]) -> [u8; 20];
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod helper {
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};

        #[derive(Clone, Debug)]
        pub(crate) struct MessageDigest {
            seed: u32,
        }

        impl From<u32> for MessageDigest {
            fn from(seed: u32) -> Self {
                Self { seed }
            }
        }

        impl Layer for MessageDigest {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for MessageDigest {}

        impl Port for MessageDigest {}

        impl DrivenPort for MessageDigest {}

        impl super::super::MessageDigest for MessageDigest {
            fn compute_digest(&self, message: &[u8]) -> [u8; 20] {
                let mut checksum: u32 = 0;
                for byte in message {
                    let sum = checksum ^ u32::from(*byte);
                    checksum = sum.wrapping_mul(self.seed);
                }
                let mut digest = [0; 20];
                digest[..4].copy_from_slice(&checksum.to_le_bytes());
                digest
            }
        }
    }
}
