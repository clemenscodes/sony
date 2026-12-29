mod error;

pub use error::HeaderError;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_blob::Blob;
use sony_core_content_identifier::ContentIdentifier;
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Header {
    metadata_offset: usize,
    metadata_count: usize,
    metadata_length: usize,
    file_count: usize,
    contents_offset: usize,
    contents_length: usize,
    content_identifier: ContentIdentifier,
    vector: [u8; Header::VECTOR],
}

impl Layer for Header {
    type Layer = DomainLayer;
}

impl ValueObject for Header {}

impl Header {
    pub const VECTOR: usize = 16;

    pub(crate) const LENGTH: usize = 0x80;

    const MAGIC: [u8; 4] = [0x7F, 0x50, 0x4B, 0x47];
    const RELEASE: u16 = 0x8000;
    const PLATFORM: u16 = 1;

    pub(crate) fn content_identifier(&self) -> &ContentIdentifier {
        &self.content_identifier
    }

    pub(crate) fn metadata_offset(&self) -> usize {
        self.metadata_offset
    }

    pub(crate) fn metadata_count(&self) -> usize {
        self.metadata_count
    }

    pub(crate) fn metadata_length(&self) -> usize {
        self.metadata_length
    }

    pub(crate) fn file_count(&self) -> usize {
        self.file_count
    }

    pub(crate) fn contents_offset(&self) -> usize {
        self.contents_offset
    }

    pub(crate) fn contents_length(&self) -> usize {
        self.contents_length
    }

    pub(crate) fn vector(&self) -> &[u8; Self::VECTOR] {
        &self.vector
    }

    fn try_check_format(header_bytes: &[u8]) -> Result<(), HeaderError> {
        let magic: Field<4> = Field::from(&header_bytes[0x00..0x04]);
        let magic = *magic.bytes();
        if magic != Self::MAGIC {
            return Err(HeaderError::Magic { magic });
        }
        let release: Field<2> = Field::from(&header_bytes[0x04..0x06]);
        let release = u16::from(release);
        if release != Self::RELEASE {
            return Err(HeaderError::Release { release });
        }
        let platform: Field<2> = Field::from(&header_bytes[0x06..0x08]);
        let platform = u16::from(platform);
        if platform != Self::PLATFORM {
            return Err(HeaderError::Platform { platform });
        }
        Ok(())
    }
}

impl From<(usize, usize)> for Header {
    fn from((file_count, contents_length): (usize, usize)) -> Self {
        let metadata_offset = Self::LENGTH;
        let metadata_count = 0;
        let metadata_length = 0;
        let contents_offset = Self::LENGTH;
        let content_identifier = ContentIdentifier::default();
        let vector = [0; Self::VECTOR];
        Self {
            metadata_offset,
            metadata_count,
            metadata_length,
            file_count,
            contents_offset,
            contents_length,
            content_identifier,
            vector,
        }
    }
}

impl From<&Header> for [u8; Header::LENGTH] {
    fn from(header: &Header) -> Self {
        let metadata_offset: Field<4> = Field::from(header.metadata_offset);
        let metadata_count: Field<4> = Field::from(header.metadata_count);
        let metadata_length: Field<4> = Field::from(header.metadata_length);
        let file_count: Field<4> = Field::from(header.file_count);
        let length: Field<8> = Field::from(Header::LENGTH + header.contents_length);
        let contents_offset: Field<8> = Field::from(header.contents_offset);
        let contents_length: Field<8> = Field::from(header.contents_length);
        let mut bytes = [0; Header::LENGTH];
        bytes[0x00..0x04].copy_from_slice(&Header::MAGIC);
        bytes[0x04..0x06].copy_from_slice(&Header::RELEASE.to_be_bytes());
        bytes[0x06..0x08].copy_from_slice(&Header::PLATFORM.to_be_bytes());
        bytes[0x08..0x0C].copy_from_slice(metadata_offset.bytes());
        bytes[0x0C..0x10].copy_from_slice(metadata_count.bytes());
        bytes[0x10..0x14].copy_from_slice(metadata_length.bytes());
        bytes[0x14..0x18].copy_from_slice(file_count.bytes());
        bytes[0x18..0x20].copy_from_slice(length.bytes());
        bytes[0x20..0x28].copy_from_slice(contents_offset.bytes());
        bytes[0x28..0x30].copy_from_slice(contents_length.bytes());
        bytes[0x30..0x60].copy_from_slice(header.content_identifier.bytes());
        bytes[0x70..0x80].copy_from_slice(&header.vector);
        bytes
    }
}

impl TryFrom<&Blob> for Header {
    type Error = HeaderError;

    fn try_from(package: &Blob) -> Result<Self, Self::Error> {
        let header_bytes = package.try_read_chunk(0, Self::LENGTH)?;
        Self::try_check_format(header_bytes)?;
        let content_identifier: Field<{ ContentIdentifier::LENGTH }> = Field::from(
            &header_bytes[0x30..0x60],
        );
        let content_identifier = ContentIdentifier::try_from(*content_identifier.bytes())?;
        let metadata_offset: Field<4> = Field::from(&header_bytes[0x08..0x0C]);
        let metadata_offset = usize::from(metadata_offset);
        let metadata_count: Field<4> = Field::from(&header_bytes[0x0C..0x10]);
        let metadata_count = usize::from(metadata_count);
        let metadata_length: Field<4> = Field::from(&header_bytes[0x10..0x14]);
        let metadata_length = usize::from(metadata_length);
        let file_count: Field<4> = Field::from(&header_bytes[0x14..0x18]);
        let file_count = usize::from(file_count);
        let contents_offset: Field<8> = Field::from(&header_bytes[0x20..0x28]);
        let contents_offset = usize::from(contents_offset);
        let contents_length: Field<8> = Field::from(&header_bytes[0x28..0x30]);
        let contents_length = usize::from(contents_length);
        let vector: Field<{ Header::VECTOR }> = Field::from(&header_bytes[0x70..0x80]);
        let vector = *vector.bytes();
        Ok(Self {
            metadata_offset,
            metadata_count,
            metadata_length,
            file_count,
            contents_offset,
            contents_length,
            content_identifier,
            vector,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::ToString;
    use sony_core_content_identifier::ContentIdentifierError;

    mod fixture {
        use super::*;

        pub(super) fn blob_factory() -> Blob {
            let header = Header::from((2, 3));
            let bytes = <[u8; Header::LENGTH]>::from(&header);
            Blob::from(bytes.as_slice())
        }
    }

    #[test]
    fn a_header_goes_out_to_bytes_and_comes_back_the_same() {
        let blob = fixture::blob_factory();

        let header = Header::try_from(&blob).unwrap();

        assert_eq!(header, Header::from((2, 3)));
        assert_eq!(&blob.bytes()[0x18..0x20], &[0, 0, 0, 0, 0, 0, 0, 0x83]);
    }

    #[test]
    fn another_magic_is_an_error() {
        let blob = fixture::blob_factory().write_chunk(0x00, b"PSAR");

        let header = Header::try_from(&blob);

        let magic = *b"PSAR";
        assert_eq!(header.unwrap_err(), HeaderError::Magic { magic });
    }

    #[test]
    fn a_file_shorter_than_a_header_is_an_error() {
        let blob = Blob::from([0x7F, 0x50, 0x4B, 0x47].as_slice());

        let header = Header::try_from(&blob);

        let byte_count: usize = 4;
        assert_eq!(header.unwrap_err(), HeaderError::Length { byte_count });
    }

    #[test]
    fn another_release_is_an_error() {
        let blob = fixture::blob_factory().write_chunk(0x04, &[0, 0]);

        let header = Header::try_from(&blob);

        let release: u16 = 0;
        assert_eq!(header.unwrap_err(), HeaderError::Release { release });
    }

    #[test]
    fn another_platform_is_an_error() {
        let blob = fixture::blob_factory().write_chunk(0x07, &[2]);

        let header = Header::try_from(&blob);

        let platform: u16 = 2;
        assert_eq!(header.unwrap_err(), HeaderError::Platform { platform });
    }

    #[test]
    fn a_content_identifier_with_a_byte_that_is_no_letter_is_an_error() {
        let blob = fixture::blob_factory().write_chunk(0x30, &[1]);

        let header = Header::try_from(&blob);

        let content_identifier = ContentIdentifierError::Letter { byte: 1 };
        let error = HeaderError::ContentIdentifier { content_identifier };
        assert_eq!(header.unwrap_err(), error);
    }

    #[test]
    fn every_field_of_a_header_is_read_from_its_offset() {
        let vector = [0x11; Header::VECTOR];
        let blob = Blob::from([0; Header::LENGTH].as_slice())
            .write_chunk(0x00, &[0x7F, 0x50, 0x4B, 0x47, 0x80, 0, 0, 1])
            .write_chunk(0x08, &[0, 0, 0, 0xC0, 0, 0, 0, 8])
            .write_chunk(0x10, &[0, 0, 0, 0xC4, 0, 0, 0, 12])
            .write_chunk(0x18, &[0, 0, 0, 0, 0, 4, 0xDD, 0x90])
            .write_chunk(0x20, &[0, 0, 0, 0, 0, 0, 1, 0x80])
            .write_chunk(0x28, &[0, 0, 0, 0, 0, 4, 0xDB, 0xB0])
            .write_chunk(0x30, b"EP0000-XBRK00000_00-XBREAKTESTLABEL0")
            .write_chunk(0x70, &vector);

        let header = Header::try_from(&blob).unwrap();

        let content_identifier = header.content_identifier().to_string();
        assert_eq!(header.metadata_offset(), 0xC0);
        assert_eq!(header.metadata_count(), 8);
        assert_eq!(header.metadata_length(), 0xC4);
        assert_eq!(header.file_count(), 12);
        assert_eq!(header.contents_offset(), 0x180);
        assert_eq!(header.contents_length(), 318384);
        assert_eq!(content_identifier, "EP0000-XBRK00000_00-XBREAKTESTLABEL0");
        assert_eq!(header.vector(), &vector);
    }
}
