mod error;

pub mod section;

pub use error::MetadataError;

use crate::header::Header;
use crate::information::Information;
use crate::metadata::section::Section;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_blob::Blob;
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Metadata {
    sections: Vec<Section>,
    keys: Vec<Field<{ Metadata::KEY }>>,
}

impl Layer for Metadata {
    type Layer = DomainLayer;
}

impl ValueObject for Metadata {}

impl Metadata {
    const KEY: usize = 16;
    const HEADER: usize = 0x20;

    pub fn sections(&self) -> &[Section] {
        &self.sections
    }

    pub fn try_read_ciphertext<'blob>(
        signed_blob: &'blob Blob,
        header: &Header,
    ) -> Result<&'blob [u8], MetadataError> {
        let offset = header.metadata_offset() + Header::LENGTH + Information::LENGTH;
        let ciphertext = signed_blob.bytes().get(offset..header.length());
        let byte_count = signed_blob.length();
        ciphertext.ok_or(MetadataError::Length { byte_count })
    }

    pub(crate) fn maybe_key(&self, index: usize) -> Option<&[u8; Self::KEY]> {
        self.keys.get(index).map(Field::bytes)
    }
}

impl TryFrom<(&Blob, usize)> for Metadata {
    type Error = MetadataError;

    fn try_from((headers, byte_count): (&Blob, usize)) -> Result<Self, Self::Error> {
        let error = MetadataError::Length { byte_count };
        let counts: Field<8> = headers.try_read_field(0x0C).or(Err(error))?;
        let section_count: Field<4> = Field::from(&counts.bytes()[..4]);
        let key_count: Field<4> = Field::from(&counts.bytes()[4..]);
        let sections_length = Section::LENGTH * usize::from(section_count);
        let section_bytes = headers.try_read_chunk(Self::HEADER, sections_length);
        let section_bytes = section_bytes.or(Err(error))?;
        let (section_chunks, _) = section_bytes.as_chunks::<{ Section::LENGTH }>();
        let sections = section_chunks
            .iter()
            .map(|chunk| Field::from(chunk.as_slice()))
            .map(Section::from)
            .filter(Section::has_program)
            .collect();
        let keys_offset = Self::HEADER + sections_length;
        let keys_length = Self::KEY * usize::from(key_count);
        let key_bytes = headers.try_read_chunk(keys_offset, keys_length);
        let key_bytes = key_bytes.or(Err(error))?;
        let (key_chunks, _) = key_bytes.as_chunks::<{ Metadata::KEY }>();
        let keys = key_chunks
            .iter()
            .map(|chunk| Field::from(chunk.as_slice()))
            .collect();
        Ok(Self { sections, keys })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::elf::tests::fixture::signed_blob_factory;

    pub(crate) mod fixture {
        use super::*;

        pub(crate) fn headers_factory() -> Blob {
            Blob::from([0; 0x70].as_slice())
                .write_chunk(0x0C, &[0, 0, 0, 1, 0, 0, 0, 2])
                .write_chunk(0x20, &[0, 0, 0, 0, 0, 0, 3, 0])
                .write_chunk(0x28, &[0, 0, 0, 0, 0, 0, 0, 0x20])
                .write_chunk(0x30, &[0, 0, 0, 2, 0, 0, 0, 0])
                .write_chunk(0x40, &[0, 0, 0, 3, 0, 0, 0, 0])
                .write_chunk(0x48, &[0, 0, 0, 1, 0, 0, 0, 2])
                .write_chunk(0x50, &[0x33; 0x10])
                .write_chunk(0x60, &[0x44; 0x10])
        }
    }

    #[test]
    fn metadata_has_its_sections_and_its_keys() {
        let headers = fixture::headers_factory();

        let metadata = Metadata::try_from((&headers, 0x400)).unwrap();

        assert_eq!(metadata.sections().len(), 1);
        assert_eq!(metadata.maybe_key(0), Some(&[0x33; 0x10]));
        assert_eq!(metadata.maybe_key(1), Some(&[0x44; 0x10]));
        assert_eq!(metadata.maybe_key(2), None);
    }

    #[test]
    fn a_section_that_is_no_program_or_has_no_key_is_passed_over() {
        let headers = fixture::headers_factory().write_chunk(0x33, &[1]);
        let key_headers = fixture::headers_factory().write_chunk(0x43, &[1]);

        let outcomes = [headers, key_headers].map(|headers| Metadata::try_from((&headers, 0x400)));

        for outcome in outcomes {
            let metadata = outcome.unwrap();
            assert_eq!(metadata.sections(), &[]);
        }
    }

    #[test]
    fn headers_that_end_too_early_are_an_error() {
        let headers = fixture::headers_factory();
        let byte_counts = [0x10, 0x30, 0x60];

        let outcomes = byte_counts.map(|byte_count| {
            let headers = Blob::from(&headers.bytes()[..byte_count]);
            Metadata::try_from((&headers, 0x400))
        });

        let byte_count: usize = 0x400;
        for outcome in outcomes {
            assert_eq!(outcome.unwrap_err(), MetadataError::Length { byte_count });
        }
    }

    #[test]
    fn the_ciphertext_reaches_from_the_information_to_the_length_of_the_header() {
        let signed_blob = signed_blob_factory().write_chunk(0x160, &[7]);
        let header = Header::try_from(&signed_blob).unwrap();

        let ciphertext = Metadata::try_read_ciphertext(&signed_blob, &header).unwrap();

        assert_eq!(ciphertext.len(), 0x70);
        assert_eq!(ciphertext[0], 7);
    }

    #[test]
    fn a_header_that_ends_before_its_ciphertext_is_an_error() {
        let signed_blob = signed_blob_factory().write_chunk(0x16, &[1, 0]);
        let header = Header::try_from(&signed_blob).unwrap();

        let ciphertext = Metadata::try_read_ciphertext(&signed_blob, &header);

        let byte_count: usize = 0x400;
        assert_eq!(
            ciphertext.unwrap_err(),
            MetadataError::Length { byte_count }
        );
    }

    #[test]
    fn metadata_may_have_no_section_and_no_key() {
        let headers = Blob::from([0; Metadata::HEADER].as_slice());

        let metadata = Metadata::try_from((&headers, 0x400)).unwrap();

        assert_eq!(metadata.sections(), &[]);
        assert_eq!(metadata.maybe_key(0), None);
    }

    #[test]
    fn a_header_longer_than_its_file_is_an_error() {
        let signed_blob = signed_blob_factory().write_chunk(0x16, &[0x10, 0]);
        let header = Header::try_from(&signed_blob).unwrap();

        let ciphertext = Metadata::try_read_ciphertext(&signed_blob, &header);

        let byte_count: usize = 0x400;
        assert_eq!(
            ciphertext.unwrap_err(),
            MetadataError::Length { byte_count }
        );
    }
}
