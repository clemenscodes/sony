use domain_driven_design_application::port::DrivenPort;

pub trait AuthenticationCode: DrivenPort {
    fn compute_code(&self, key: &[u8; 16], message: &[u8]) -> [u8; 16];
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod helper {
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};

        #[derive(Clone, Debug)]
        pub(crate) struct AuthenticationCode;

        impl Layer for AuthenticationCode {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for AuthenticationCode {}

        impl Port for AuthenticationCode {}

        impl DrivenPort for AuthenticationCode {}

        impl super::super::AuthenticationCode for AuthenticationCode {
            fn compute_code(&self, key: &[u8; 16], message: &[u8]) -> [u8; 16] {
                let mut code = *key;
                for (index, byte) in message.iter().enumerate() {
                    code[index % 16] ^= byte;
                }
                code
            }
        }
    }
}
