use aes::Aes128;
use cmac::{Cmac, KeyInit, Mac};
use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use sony_application::port::authentication_code;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct AuthenticationCode;

impl Layer for AuthenticationCode {
    type Layer = InfrastructureLayer;
}

impl Adapter for AuthenticationCode {}

impl Port for AuthenticationCode {}

impl DrivenPort for AuthenticationCode {}

impl From<()> for AuthenticationCode {
    fn from(_: ()) -> Self {
        Self
    }
}

impl authentication_code::AuthenticationCode for AuthenticationCode {
    fn compute_code(&self, key: &[u8; 16], message: &[u8]) -> [u8; 16] {
        let mut cipher: Cmac<Aes128> = Cmac::new(key.into());
        cipher.update(message);
        cipher.finalize().into_bytes().into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sony_application::port::authentication_code::AuthenticationCode as AuthenticationCodePort;

    #[test]
    fn a_message_yields_the_code_the_standard_states() {
        let authentication_code = AuthenticationCode::from(());
        let key = [
            0x2B, 0x7E, 0x15, 0x16, 0x28, 0xAE, 0xD2, 0xA6, 0xAB, 0xF7, 0x15, 0x88, 0x09, 0xCF,
            0x4F, 0x3C,
        ];
        let message = [
            0x6B, 0xC1, 0xBE, 0xE2, 0x2E, 0x40, 0x9F, 0x96, 0xE9, 0x3D, 0x7E, 0x11, 0x73, 0x93,
            0x17, 0x2A,
        ];

        let code = authentication_code.compute_code(&key, &message);

        let expectation = [
            0x07, 0x0A, 0x16, 0xB4, 0x6B, 0x4D, 0x41, 0x44, 0xF7, 0x9B, 0xDD, 0x9D, 0xD0, 0x4A,
            0x28, 0x7C,
        ];
        assert_eq!(code, expectation);
    }
}
