mod error;

pub use error::HeaderError;

use crate::record::Record;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_blob::Blob;
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Header {
    contents_offset: usize,
    record_length: usize,
    count: usize,
    block_length: usize,
}

impl Layer for Header {
    type Layer = DomainLayer;
}

impl ValueObject for Header {}

impl Header {
    pub(crate) const LENGTH: usize = 0x20;
    pub(crate) const BLOCK: usize = 65536;
    pub(crate) const FIELD_LENGTH: usize = 2;

    const MAGIC: [u8; 4] = *b"PSAR";
    const PACKER: [u8; 4] = *b"zlib";
    const MAJOR_VERSION: u16 = 1;
    const DISC_VERSION: u16 = 3;
    const STORE_VERSION: u16 = 4;
    const CEILING: usize = 256;

    pub(crate) fn contents_offset(&self) -> usize {
        self.contents_offset
    }

    pub(crate) fn record_length(&self) -> usize {
        self.record_length
    }

    pub(crate) fn count(&self) -> usize {
        self.count
    }

    pub(crate) fn block_length(&self) -> usize {
        self.block_length
    }

    pub(crate) fn compute_field_length(block_length: usize) -> usize {
        let mut field_length = 1;
        let mut ceiling = Self::CEILING;
        while block_length > ceiling {
            field_length += 1;
            ceiling *= Self::CEILING;
        }
        field_length
    }

    fn try_check_format(header_bytes: &[u8]) -> Result<(), HeaderError> {
        let major_version: Field<2> = Field::from(&header_bytes[0x04..0x06]);
        let major_version = u16::from(major_version);
        let minor_version: Field<2> = Field::from(&header_bytes[0x06..0x08]);
        let minor_version = u16::from(minor_version);
        let minor_versions = [Self::DISC_VERSION, Self::STORE_VERSION];
        if major_version != Self::MAJOR_VERSION || !minor_versions.contains(&minor_version) {
            return Err(HeaderError::Version {
                major_version,
                minor_version,
            });
        }
        let packer: Field<4> = Field::from(&header_bytes[0x08..0x0C]);
        let packer = *packer.bytes();
        if packer != Self::PACKER {
            return Err(HeaderError::Packer { packer });
        }
        Ok(())
    }
}

impl From<(usize, usize)> for Header {
    fn from((count, block_count): (usize, usize)) -> Self {
        let record_length = Record::LENGTH;
        let records_length = record_length * count;
        let contents_offset = Self::LENGTH + records_length + Self::FIELD_LENGTH * block_count;
        let block_length = Self::BLOCK;
        Self {
            contents_offset,
            record_length,
            count,
            block_length,
        }
    }
}

impl From<&Header> for [u8; Header::LENGTH] {
    fn from(header: &Header) -> Self {
        let contents_offset: Field<4> = Field::from(header.contents_offset);
        let record_length: Field<4> = Field::from(header.record_length);
        let count: Field<4> = Field::from(header.count);
        let block_length: Field<4> = Field::from(header.block_length);
        let mut bytes = [0; Header::LENGTH];
        bytes[0x00..0x04].copy_from_slice(&Header::MAGIC);
        bytes[0x04..0x06].copy_from_slice(&Header::MAJOR_VERSION.to_be_bytes());
        bytes[0x06..0x08].copy_from_slice(&Header::STORE_VERSION.to_be_bytes());
        bytes[0x08..0x0C].copy_from_slice(&Header::PACKER);
        bytes[0x0C..0x10].copy_from_slice(contents_offset.bytes());
        bytes[0x10..0x14].copy_from_slice(record_length.bytes());
        bytes[0x14..0x18].copy_from_slice(count.bytes());
        bytes[0x18..0x1C].copy_from_slice(block_length.bytes());
        bytes
    }
}

impl TryFrom<&Blob> for Header {
    type Error = HeaderError;

    fn try_from(archive: &Blob) -> Result<Self, Self::Error> {
        let magic = archive.bytes().get(..Self::MAGIC.len()).unwrap_or_default();
        if magic != Self::MAGIC {
            let magic = magic.to_vec();
            return Err(HeaderError::Magic { magic });
        }
        let header_bytes = archive.try_read_chunk(0, Self::LENGTH)?;
        Self::try_check_format(header_bytes)?;
        let contents_offset: Field<4> = Field::from(&header_bytes[0x0C..0x10]);
        let contents_offset = usize::from(contents_offset);
        let record_length: Field<4> = Field::from(&header_bytes[0x10..0x14]);
        let record_length = usize::from(record_length);
        if record_length < Record::LENGTH {
            return Err(HeaderError::RecordLength { record_length });
        }
        let count: Field<4> = Field::from(&header_bytes[0x14..0x18]);
        let count = usize::from(count);
        let block_length: Field<4> = Field::from(&header_bytes[0x18..0x1C]);
        let block_length = usize::from(block_length);
        Ok(Self {
            contents_offset,
            record_length,
            count,
            block_length,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let header = Header::from((2, 3));
        let blob = fixture::blob_factory();

        let header_copy = Header::try_from(&blob).unwrap();

        assert_eq!(header_copy, header);
        assert_eq!(header.contents_offset(), 0x20 + 60 + 6);
    }

    #[test]
    fn the_version_of_a_disc_is_read() {
        let blob = fixture::blob_factory().write_chunk(0x07, &[3]);

        let header = Header::try_from(&blob);

        assert!(header.is_ok());
    }

    #[test]
    fn another_version_is_an_error() {
        let blob = fixture::blob_factory().write_chunk(0x07, &[9]);

        let header = Header::try_from(&blob);

        let error = HeaderError::Version {
            major_version: 1,
            minor_version: 9,
        };
        assert_eq!(header.unwrap_err(), error);
    }

    #[test]
    fn another_packer_is_an_error() {
        let blob = fixture::blob_factory().write_chunk(0x08, b"lzma");

        let header = Header::try_from(&blob);

        let packer = *b"lzma";
        assert_eq!(header.unwrap_err(), HeaderError::Packer { packer });
    }

    #[test]
    fn another_magic_is_an_error() {
        let blob = Blob::from(b"PSAF and more".as_slice());

        let header = Header::try_from(&blob);

        let magic = b"PSAF".to_vec();
        assert_eq!(header.unwrap_err(), HeaderError::Magic { magic });
    }

    #[test]
    fn a_file_shorter_than_a_header_is_an_error() {
        let blob = Blob::from(b"PSAR\0\x01\0\x03zlib".as_slice());

        let header = Header::try_from(&blob);

        let byte_count: usize = 12;
        assert_eq!(header.unwrap_err(), HeaderError::Length { byte_count });
    }

    #[test]
    fn the_length_of_a_field_follows_from_the_length_of_a_block() {
        let block_lengths = [256, 65536, 65537];

        let field_lengths = block_lengths.map(Header::compute_field_length);

        assert_eq!(field_lengths, [1, 2, 3]);
    }

    #[test]
    fn a_header_with_records_too_short_is_an_error() {
        let header_bytes = <[u8; Header::LENGTH]>::from(&Header::from((1, 1)));
        let archive = Blob::from(header_bytes.as_slice()).write_chunk(0x10, &[0, 0, 0, 29]);

        let header = Header::try_from(&archive);

        let record_length: usize = 29;
        assert_eq!(
            header.unwrap_err(),
            HeaderError::RecordLength { record_length }
        );
    }

    #[test]
    fn every_field_of_a_header_has_its_offset() {
        let header = Header::from((2, 3));

        let bytes = <[u8; Header::LENGTH]>::from(&header);

        let expectation = [
            0x50, 0x53, 0x41, 0x52, 0, 1, 0, 4, 0x7A, 0x6C, 0x69, 0x62, 0, 0, 0, 0x62, 0, 0, 0, 30,
            0, 0, 0, 2, 0, 1, 0, 0, 0, 0, 0, 0,
        ];
        assert_eq!(bytes, expectation);
    }

    #[test]
    fn a_version_near_the_ones_of_a_disc_and_the_store_is_an_error() {
        let versions = [(1, 2), (2, 3)];

        let outcomes = versions.map(|(major_version, minor_version)| {
            let blob = fixture::blob_factory()
                .write_chunk(0x04, &[0, major_version, 0, minor_version]);
            Header::try_from(&blob)
        });

        let errors = versions.map(|(major_version, minor_version)| {
            Err(HeaderError::Version {
                major_version: u16::from(major_version),
                minor_version: u16::from(minor_version),
            })
        });
        assert_eq!(outcomes, errors);
    }
}
