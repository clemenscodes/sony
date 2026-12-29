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
    use aes::cipher::BlockCipherDecrypt;
    use domain_driven_design_application::query::SynchronousQueryHandler;
    use sony_application::licenses::Licenses;
    use sony_application::licenses::adapters::LicenseAdapters;
    use sony_application::licenses::derivation::Derivation;
    use sony_application::licenses::verification::Verification;
    use sony_application::port::authentication_code::AuthenticationCode as AuthenticationCodePort;
    use sony_application::port::block_cipher;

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
        pub(super) struct Adapters;

        impl Layer for Adapters {
            type Layer = InfrastructureLayer;
        }

        impl LicenseAdapters for Adapters {
            type BlockCipher = BlockCipher;
            type AuthenticationCode = AuthenticationCode;
        }
    }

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

    #[test]
    fn a_license_yields_the_klicensee_that_opens_its_protected_file() {
        let authentication_code = AuthenticationCode::from(());
        let licenses: Licenses<helper::Adapters> = Licenses::from((
            helper::BlockCipher,
            authentication_code,
        ));
        let mut edata = vec![0; 0x100];
        edata[0x00..0x0C].copy_from_slice(b"NPD\0\0\0\0\x02\0\0\0\x02");
        edata[0x10..0x34].copy_from_slice(b"UP9000-TEST00000_00-SONYTESTPACKAGE0");
        edata[0x80..0x88].copy_from_slice(&[0, 0, 0, 0x0C, 0, 0, 0x40, 0]);
        edata[0x8E..0x90].copy_from_slice(&[0x12, 0x34]);
        edata[0xA0..0xB0].copy_from_slice(&[
            0xCC, 0x51, 0xA3, 0xC9, 0xBB, 0x08, 0xE4, 0x07, 0x3A, 0x18, 0x77, 0x79, 0xF3, 0xDE,
            0x0A, 0x1E,
        ]);

        let klicensee = licenses
            .resolve_query(Derivation::from(vec![0; 16]))
            .unwrap();

        let expectation = [
            0xA0, 0xB2, 0x1C, 0x84, 0xD2, 0xEF, 0x63, 0x69, 0x9E, 0x75, 0xC3, 0x4E, 0xED, 0x05,
            0x53, 0x80,
        ];
        let klicensee_bytes = *klicensee.bytes();
        let verification = Verification::from((edata, klicensee));
        let content = licenses.resolve_query(verification).unwrap();
        assert_eq!(klicensee_bytes, expectation);
        assert_eq!(content.identifier(), "UP9000-TEST00000_00-SONYTESTPACKAGE0");
        assert_eq!(content.block_length(), 0x4000);
        assert_eq!(content.length(), 0x1234);
    }
}
