mod error;

pub use error::HeaderError;

use crate::code::AuthenticationCode;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_blob::Blob;
use sony_core_content_identifier::ContentIdentifier;
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Header {
    content_identifier: ContentIdentifier,
    block_length: usize,
    length: usize,
    message: [u8; Header::MESSAGE],
    authentication_code: AuthenticationCode,
}

impl Layer for Header {
    type Layer = DomainLayer;
}

impl ValueObject for Header {}

impl Header {
    const LENGTH: usize = 0x100;
    const MESSAGE: usize = 0xA0;
    const MAGIC: [u8; 4] = *b"NPD\0";
    const VERSION: u32 = 2;
    const LICENSE: u32 = 2;
    const FLAGS: u32 = 0x0C;

    pub fn message(&self) -> &[u8] {
        &self.message
    }

    pub(crate) fn authentication_code(&self) -> AuthenticationCode {
        self.authentication_code
    }

    pub(crate) fn content_identifier(&self) -> &ContentIdentifier {
        &self.content_identifier
    }

    pub(crate) fn block_length(&self) -> usize {
        self.block_length
    }

    pub(crate) fn length(&self) -> usize {
        self.length
    }
}

impl TryFrom<&Blob> for Header {
    type Error = HeaderError;

    fn try_from(edata: &Blob) -> Result<Self, Self::Error> {
        let header_bytes = edata.try_read_chunk(0, Self::LENGTH)?;
        let magic: Field<4> = Field::from(&header_bytes[0x00..0x04]);
        if magic.bytes() != &Self::MAGIC {
            let magic = *magic.bytes();
            return Err(HeaderError::Magic { magic });
        }
        let version: Field<4> = Field::from(&header_bytes[0x04..0x08]);
        let version = u32::from(version);
        if version != Self::VERSION {
            return Err(HeaderError::Version { version });
        }
        let license: Field<4> = Field::from(&header_bytes[0x08..0x0C]);
        let license = u32::from(license);
        if license != Self::LICENSE {
            return Err(HeaderError::License { license });
        }
        let flags: Field<4> = Field::from(&header_bytes[0x80..0x84]);
        let flags = u32::from(flags);
        if flags != Self::FLAGS {
            return Err(HeaderError::Flags { flags });
        }
        let content_identifier: Field<{ ContentIdentifier::LENGTH }> = Field::from(
            &header_bytes[0x10..0x40],
        );
        let content_identifier = ContentIdentifier::try_from(*content_identifier.bytes())?;
        let block_length: Field<4> = Field::from(&header_bytes[0x84..0x88]);
        let block_length = usize::from(block_length);
        let length: Field<8> = Field::from(&header_bytes[0x88..0x90]);
        let length = usize::from(length);
        let message: Field<{ Header::MESSAGE }> = Field::from(&header_bytes[..Self::MESSAGE]);
        let message = *message.bytes();
        let code_field: Field<{ AuthenticationCode::LENGTH }> = Field::from(
            &header_bytes[Self::MESSAGE..Self::MESSAGE + AuthenticationCode::LENGTH],
        );
        let authentication_code = AuthenticationCode::from(*code_field.bytes());
        Ok(Self {
            content_identifier,
            block_length,
            length,
            message,
            authentication_code,
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use sony_core_content_identifier::ContentIdentifierError;

    pub(crate) mod fixture {
        use super::*;

        pub(crate) fn blob_factory() -> Blob {
            Blob::from([0; Header::LENGTH].as_slice())
                .write_chunk(0x00, b"NPD\0")
                .write_chunk(0x04, &[0, 0, 0, 2])
                .write_chunk(0x08, &[0, 0, 0, 2])
                .write_chunk(0x10, b"UP9000-TEST_")
                .write_chunk(0x80, &[0, 0, 0, 0x0C])
                .write_chunk(0x84, &[0, 0, 0x40, 0])
                .write_chunk(0x88, &[0, 0, 0, 0, 0, 0, 0x12, 0x34])
                .write_chunk(0xA0, &[0xCC; 16])
        }

        pub(crate) fn header_factory() -> Header {
            let blob = blob_factory();
            Header::try_from(&blob).unwrap()
        }
    }

    #[test]
    fn a_header_has_the_message_and_the_authentication_code_of_its_file() {
        let blob = fixture::blob_factory();

        let header = Header::try_from(&blob).unwrap();

        let authentication_code = AuthenticationCode::from([0xCC; AuthenticationCode::LENGTH]);
        assert_eq!(header.message(), &blob.bytes()[..0xA0]);
        assert_eq!(header.authentication_code(), authentication_code);
    }

    #[test]
    fn a_file_shorter_than_a_header_is_an_error() {
        let blob = Blob::from(b"NPD\0".as_slice());

        let header = Header::try_from(&blob);

        let byte_count: usize = 4;
        assert_eq!(header.unwrap_err(), HeaderError::Length { byte_count });
    }

    #[test]
    fn a_magic_of_another_format_is_an_error() {
        let blob = fixture::blob_factory().write_chunk(0x00, b"PSAR");

        let header = Header::try_from(&blob);

        let magic = *b"PSAR";
        assert_eq!(header.unwrap_err(), HeaderError::Magic { magic });
    }

    #[test]
    fn another_version_is_an_error() {
        let blob = fixture::blob_factory().write_chunk(0x07, &[3]);

        let header = Header::try_from(&blob);

        let version: u32 = 3;
        assert_eq!(header.unwrap_err(), HeaderError::Version { version });
    }

    #[test]
    fn another_license_is_an_error() {
        let blob = fixture::blob_factory().write_chunk(0x0B, &[1]);

        let header = Header::try_from(&blob);

        let license: u32 = 1;
        assert_eq!(header.unwrap_err(), HeaderError::License { license });
    }

    #[test]
    fn a_value_of_the_flags_nobody_has_read_is_an_error() {
        let blob = fixture::blob_factory().write_chunk(0x83, &[1]);

        let header = Header::try_from(&blob);

        let flags: u32 = 1;
        assert_eq!(header.unwrap_err(), HeaderError::Flags { flags });
    }

    #[test]
    fn a_content_identifier_with_a_byte_that_is_no_letter_is_an_error() {
        let blob = fixture::blob_factory().write_chunk(0x10, &[1]);

        let header = Header::try_from(&blob);

        let content_identifier = ContentIdentifierError::Letter { byte: 1 };
        let error = HeaderError::ContentIdentifier { content_identifier };
        assert_eq!(header.unwrap_err(), error);
    }
}
