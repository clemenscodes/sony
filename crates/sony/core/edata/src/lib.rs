#![no_std]

mod error;

pub mod code;
pub mod header;

pub use error::EdataError;

use crate::code::AuthenticationCode;
use crate::header::Header;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_content_identifier::ContentIdentifier;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Edata {
    header: Header,
}

impl Layer for Edata {
    type Layer = DomainLayer;
}

impl ValueObject for Edata {}

impl Edata {
    pub const KEY: [u8; 16] = [
        0xBE, 0x95, 0x9C, 0xA8, 0x30, 0x8D, 0xEF, 0xA2, 0xE5, 0xE1, 0x80, 0xC6, 0x37, 0x12, 0xA9,
        0xAE,
    ];

    pub fn content_identifier(&self) -> &ContentIdentifier {
        self.header.content_identifier()
    }

    pub fn block_length(&self) -> usize {
        self.header.block_length()
    }

    pub fn length(&self) -> usize {
        self.header.length()
    }
}

impl TryFrom<(Header, AuthenticationCode)> for Edata {
    type Error = EdataError;

    fn try_from(
        (header, authentication_code): (Header, AuthenticationCode),
    ) -> Result<Self, Self::Error> {
        if header.authentication_code() != authentication_code {
            return Err(EdataError::Klicensee);
        }
        Ok(Self { header })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::header::tests::fixture::header_factory;

    #[test]
    fn the_authentication_code_of_its_header_opens_a_protected_file() {
        let header = header_factory();
        let authentication_code = header.authentication_code();

        let edata = Edata::try_from((header, authentication_code)).unwrap();

        assert_eq!(edata.block_length(), 0x4000);
        assert_eq!(edata.length(), 0x1234);
        assert_eq!(&edata.content_identifier().bytes()[..12], b"UP9000-TEST_");
    }

    #[test]
    fn an_authentication_code_the_header_does_not_state_is_an_error() {
        let header = header_factory();
        let authentication_code = AuthenticationCode::from([0; AuthenticationCode::LENGTH]);

        let edata = Edata::try_from((header, authentication_code));

        assert_eq!(edata.unwrap_err(), EdataError::Klicensee);
    }
}
