use domain_driven_design_application::port::DrivenPort;

pub trait PathDigest: DrivenPort {
    fn compute_digest(&self, path: &str) -> [u8; 16];
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod helper {
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};

        #[derive(Clone, Debug)]
        pub(crate) struct PathDigest;

        impl Layer for PathDigest {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for PathDigest {}

        impl Port for PathDigest {}

        impl DrivenPort for PathDigest {}

        impl super::super::PathDigest for PathDigest {
            fn compute_digest(&self, path: &str) -> [u8; 16] {
                let mut digest = [1; 16];
                for (index, byte) in path.bytes().enumerate() {
                    digest[index % 16] ^= byte;
                }
                digest
            }
        }
    }
}
