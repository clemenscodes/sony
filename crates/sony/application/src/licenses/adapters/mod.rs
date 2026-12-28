use crate::port::authentication_code::AuthenticationCode;
use crate::port::block_cipher::BlockCipher;

pub trait LicenseAdapters {
    type BlockCipher: BlockCipher;
    type AuthenticationCode: AuthenticationCode;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod helper {
        use crate::licenses::adapters::LicenseAdapters;
        use crate::port::{authentication_code, block_cipher};
        use domain_driven_design_application::layer::{ApplicationLayer, Layer};

        #[derive(Clone, Debug)]
        pub(crate) struct Adapters;

        impl Layer for Adapters {
            type Layer = ApplicationLayer;
        }

        impl LicenseAdapters for Adapters {
            type BlockCipher = block_cipher::tests::helper::BlockCipher;
            type AuthenticationCode = authentication_code::tests::helper::AuthenticationCode;
        }
    }
}
