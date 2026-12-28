mod error;

pub use error::SegmentError;

use crate::elf::Elf;
use crate::metadata::section::Section;
use crate::metadata::{Metadata, MetadataError};
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_blob::Blob;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Segment {
    ciphertext: Vec<u8>,
    key: [u8; 16],
    vector: [u8; 16],
    packing: bool,
    offset: usize,
    length: usize,
}

impl Layer for Segment {
    type Layer = DomainLayer;
}

impl ValueObject for Segment {}

impl Segment {
    pub fn ciphertext(&self) -> &[u8] {
        &self.ciphertext
    }

    pub fn key(&self) -> &[u8; 16] {
        &self.key
    }

    pub fn vector(&self) -> &[u8; 16] {
        &self.vector
    }

    pub fn has_packing(&self) -> bool {
        self.packing
    }

    pub(crate) fn offset(&self) -> usize {
        self.offset
    }

    pub(crate) fn length(&self) -> usize {
        self.length
    }
}

impl TryFrom<(&Blob, &Metadata, &Elf, &Section)> for Segment {
    type Error = SegmentError;

    fn try_from(
        (signed_blob, metadata, elf, section): (&Blob, &Metadata, &Elf, &Section),
    ) -> Result<Self, Self::Error> {
        let chunk = signed_blob.try_read_chunk(section.offset(), section.length())?;
        let ciphertext = chunk.to_vec();
        let error = MetadataError::Metadata;
        let key = metadata.maybe_key(section.key_index()).ok_or(error)?;
        let vector = metadata.maybe_key(section.vector_index()).ok_or(error)?;
        let program = elf.maybe_program(section.program_index()).ok_or(error)?;
        Ok(Self {
            ciphertext,
            key: *key,
            vector: *vector,
            packing: section.has_packing(),
            offset: program.offset(),
            length: program.length(),
        })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::elf::tests::fixture::signed_blob_factory;
    use crate::header::Header;
    use crate::metadata::tests::fixture::headers_factory;

    pub(crate) mod fixture {
        use super::*;

        pub(crate) fn segment_factory() -> Segment {
            let headers = headers_factory();
            super::helper::try_read_segment(&headers).unwrap()
        }
    }

    mod helper {
        use super::*;

        pub(super) fn try_read_segment(headers: &Blob) -> Result<Segment, SegmentError> {
            let signed_blob = signed_blob_factory();
            let header = Header::try_from(&signed_blob).unwrap();
            let elf = Elf::try_from((&signed_blob, &header)).unwrap();
            let metadata = Metadata::try_from((headers, 0x400)).unwrap();
            let section = metadata.sections()[0];
            Segment::try_from((&signed_blob, &metadata, &elf, &section))
        }
    }

    #[test]
    fn a_segment_has_the_bytes_of_its_section_and_the_offset_of_its_program() {
        let headers = headers_factory();

        let segment = helper::try_read_segment(&headers).unwrap();

        assert_eq!(segment.ciphertext(), &[0xAB; 0x20]);
        assert_eq!(segment.key(), &[0x33; 0x10]);
        assert_eq!(segment.vector(), &[0x44; 0x10]);
        assert_eq!(segment.offset(), 0x80);
        assert_eq!(segment.length(), 0x20);
        assert!(segment.has_packing());
    }

    #[test]
    fn a_section_past_the_end_of_the_file_is_an_error() {
        let headers = headers_factory().write_chunk(0x26, &[3, 0xF0]);

        let segment = helper::try_read_segment(&headers);

        let byte_count: usize = 0x400;
        assert_eq!(segment.unwrap_err(), SegmentError::Length { byte_count });
    }

    #[test]
    fn a_section_that_names_an_absent_key_vector_or_program_is_an_error() {
        let offsets = [0x47, 0x4B, 0x37];

        let outcomes = offsets.map(|offset| {
            let headers = headers_factory().write_chunk(offset, &[5]);
            helper::try_read_segment(&headers)
        });

        let metadata = MetadataError::Metadata;
        for outcome in outcomes {
            assert_eq!(outcome.unwrap_err(), SegmentError::Metadata { metadata });
        }
    }
}
