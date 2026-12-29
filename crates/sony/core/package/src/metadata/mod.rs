mod error;

pub use error::MetadataError;

use crate::header::Header;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_blob::Blob;
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Metadata {
    entry_count: usize,
}

impl Layer for Metadata {
    type Layer = DomainLayer;
}

impl ValueObject for Metadata {}

impl Metadata {
    const ENTRY: usize = 8;

    pub fn entry_count(&self) -> usize {
        self.entry_count
    }

    fn try_read_entry_end(package: &Blob, offset: usize) -> Result<usize, MetadataError> {
        let entry_bytes = package.bytes().get(offset..);
        let Some(entry_bytes) = entry_bytes else {
            let byte_count = package.length();
            return Err(MetadataError::Length { byte_count });
        };
        let byte_count = entry_bytes.len();
        let error = MetadataError::Entry { byte_count };
        let entry_header = entry_bytes.get(..Self::ENTRY).ok_or(error)?;
        let length: Field<4> = Field::from(&entry_header[0x04..0x08]);
        let entry_length = Self::ENTRY + usize::from(length);
        if entry_length > byte_count {
            return Err(error);
        }
        Ok(offset + entry_length)
    }
}

impl TryFrom<(&Blob, &Header)> for Metadata {
    type Error = MetadataError;

    fn try_from((package, header): (&Blob, &Header)) -> Result<Self, Self::Error> {
        let entry_count = header.metadata_count();
        let ceiling = header.metadata_offset() + header.metadata_length();
        let mut offset = header.metadata_offset();
        for _ in 0..entry_count {
            offset = Self::try_read_entry_end(package, offset)?;
            if offset > ceiling {
                return Err(MetadataError::Metadata { offset, ceiling });
            }
        }
        Ok(Self { entry_count })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod fixture {
        use super::*;

        pub(super) fn package_factory() -> Blob {
            let header = Header::from((0, 0));
            let bytes = <[u8; Header::LENGTH]>::from(&header);
            Blob::from(bytes.as_slice())
                .write_chunk(0x0F, &[2])
                .write_chunk(0x13, &[0x14])
                .write_chunk(0x80, &[0, 0, 0, 1, 0, 0, 0, 4, 9, 9, 9, 9])
                .write_chunk(0x8C, &[0, 0, 0, 2, 0, 0, 0, 0])
        }
    }

    #[test]
    fn metadata_states_how_many_entries_it_has() {
        let package = fixture::package_factory();
        let header = Header::try_from(&package).unwrap();

        let metadata = Metadata::try_from((&package, &header)).unwrap();

        assert_eq!(metadata.entry_count(), 2);
    }

    #[test]
    fn metadata_that_begins_past_the_end_is_an_error() {
        let package = fixture::package_factory().write_chunk(0x0A, &[0x10]);
        let header = Header::try_from(&package).unwrap();

        let metadata = Metadata::try_from((&package, &header));

        let byte_count: usize = 0x94;
        assert_eq!(metadata.unwrap_err(), MetadataError::Length { byte_count });
    }

    #[test]
    fn an_entry_without_its_header_is_an_error() {
        let package = fixture::package_factory().write_chunk(0x0B, &[0x90]);
        let header = Header::try_from(&package).unwrap();

        let metadata = Metadata::try_from((&package, &header));

        let byte_count: usize = 4;
        assert_eq!(metadata.unwrap_err(), MetadataError::Entry { byte_count });
    }

    #[test]
    fn an_entry_that_reaches_past_the_end_is_an_error() {
        let package = fixture::package_factory().write_chunk(0x93, &[1]);
        let header = Header::try_from(&package).unwrap();

        let metadata = Metadata::try_from((&package, &header));

        let byte_count: usize = 8;
        assert_eq!(metadata.unwrap_err(), MetadataError::Entry { byte_count });
    }

    #[test]
    fn an_entry_that_reaches_past_the_metadata_is_an_error() {
        let package = fixture::package_factory().write_chunk(0x13, &[0x10]);
        let header = Header::try_from(&package).unwrap();

        let metadata = Metadata::try_from((&package, &header));

        let error = MetadataError::Metadata {
            offset: 0x94,
            ceiling: 0x90,
        };
        assert_eq!(metadata.unwrap_err(), error);
    }

    #[test]
    fn bytes_after_the_last_entry_are_no_entry() {
        let package = fixture::package_factory()
            .write_chunk(0x0F, &[1])
            .write_chunk(0x8C, &[0xFF; 8]);
        let header = Header::try_from(&package).unwrap();

        let metadata = Metadata::try_from((&package, &header)).unwrap();

        assert_eq!(metadata.entry_count(), 1);
    }
}
