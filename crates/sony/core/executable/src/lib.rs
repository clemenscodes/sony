#![no_std]

extern crate alloc;

mod error;

pub mod elf;
pub mod header;
pub mod information;
pub mod license;
pub mod metadata;
pub mod segment;
pub mod vault;

pub use error::ExecutableError;

use crate::elf::Elf;
use crate::elf::table::SectionTable;
use crate::header::Header;
use crate::segment::Segment;
use alloc::vec;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_blob::Blob;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Executable {
    blob: Blob,
}

impl Layer for Executable {
    type Layer = DomainLayer;
}

impl ValueObject for Executable {}

impl Executable {
    const CEILING: usize = 0xFFFFFFFF;

    pub fn try_write_segment(
        self,
        segment: &Segment,
        bytes: &[u8],
    ) -> Result<Self, ExecutableError> {
        let length = segment.length().min(bytes.len());
        self.try_write_chunk(segment.offset(), &bytes[..length])
    }

    pub fn try_write_sections(self, section_table: &SectionTable) -> Result<Self, ExecutableError> {
        self.try_write_chunk(section_table.offset(), section_table.bytes())
    }

    fn try_write_chunk(self, offset: usize, chunk: &[u8]) -> Result<Self, ExecutableError> {
        let length = offset.saturating_add(chunk.len());
        if length > Self::CEILING {
            return Err(ExecutableError::Ceiling { length });
        }
        let blob = self.blob.write_chunk(offset, chunk);
        Ok(Self { blob })
    }
}

impl TryFrom<(&Header, &Elf)> for Executable {
    type Error = ExecutableError;

    fn try_from((header, elf): (&Header, &Elf)) -> Result<Self, Self::Error> {
        let length = header.executable_length();
        if length > Self::CEILING {
            return Err(ExecutableError::Ceiling { length });
        }
        let bytes = vec![0; length];
        let blob = Blob::from(bytes).write_chunk(0, elf.header_bytes());
        let executable = Self { blob };
        executable.try_write_chunk(elf.read_programs_offset(), &elf.concatenate_programs())
    }
}

impl From<Executable> for Vec<u8> {
    fn from(executable: Executable) -> Self {
        executable.blob.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elf::tests::fixture::signed_blob_factory;
    use crate::segment::tests::fixture::segment_factory;

    #[test]
    fn an_executable_begins_as_its_elf_and_its_programs() {
        let signed_blob = signed_blob_factory();
        let header = Header::try_from(&signed_blob).unwrap();
        let elf = Elf::try_from((&signed_blob, &header)).unwrap();

        let executable = Executable::try_from((&header, &elf)).unwrap();

        let bytes = Vec::from(executable);
        assert_eq!(bytes.len(), 0x200);
        assert_eq!(&bytes[0x00..0x40], elf.header_bytes());
        assert_eq!(&bytes[0x40..0x78], &elf.concatenate_programs());
    }

    #[test]
    fn a_segment_goes_to_the_offset_of_its_program_and_no_further_than_its_length() {
        let signed_blob = signed_blob_factory();
        let header = Header::try_from(&signed_blob).unwrap();
        let elf = Elf::try_from((&signed_blob, &header)).unwrap();
        let segment = segment_factory();
        let executable = Executable::try_from((&header, &elf)).unwrap();

        let executable = executable
            .try_write_segment(&segment, &[0xAB; 0x30])
            .unwrap();

        let bytes = Vec::from(executable);
        assert_eq!(&bytes[0x80..0xA0], &[0xAB; 0x20]);
        assert_eq!(bytes[0xA0], 0);
    }

    #[test]
    fn a_table_of_sections_past_the_length_grows_the_executable() {
        let signed_blob = signed_blob_factory().write_chunk(0x228, &[0, 0, 0, 0, 0, 0, 1, 0xF0]);
        let header = Header::try_from(&signed_blob).unwrap();
        let elf = Elf::try_from((&signed_blob, &header)).unwrap();
        let section_table = SectionTable::try_from((&signed_blob, &header, &elf)).unwrap();
        let executable = Executable::try_from((&header, &elf)).unwrap();

        let executable = executable.try_write_sections(&section_table).unwrap();

        let bytes = Vec::from(executable);
        assert_eq!(bytes.len(), 0x210);
        assert_eq!(bytes[0x1F0], 0x5A);
    }

    #[test]
    fn an_executable_longer_than_the_console_addresses_is_an_error() {
        let signed_blob = signed_blob_factory().write_chunk(0x18, &[0, 0, 0, 1, 0, 0, 0, 0]);
        let header = Header::try_from(&signed_blob).unwrap();
        let elf = Elf::try_from((&signed_blob, &header)).unwrap();

        let executable = Executable::try_from((&header, &elf));

        let length: usize = 0x100000000;
        assert_eq!(executable.unwrap_err(), ExecutableError::Ceiling { length });
    }

    #[test]
    fn programs_past_the_end_of_every_offset_are_an_error() {
        let signed_blob = signed_blob_factory().write_chunk(0x220, &[0xFF; 8]);
        let header = Header::try_from(&signed_blob).unwrap();
        let elf = Elf::try_from((&signed_blob, &header)).unwrap();

        let executable = Executable::try_from((&header, &elf));

        let length = usize::MAX;
        assert_eq!(executable.unwrap_err(), ExecutableError::Ceiling { length });
    }

    #[test]
    fn programs_past_the_length_grow_the_executable() {
        let signed_blob = signed_blob_factory().write_chunk(0x1E, &[0, 0x50]);
        let header = Header::try_from(&signed_blob).unwrap();
        let elf = Elf::try_from((&signed_blob, &header)).unwrap();

        let executable = Executable::try_from((&header, &elf)).unwrap();

        let bytes = Vec::from(executable);
        assert_eq!(bytes.len(), 0x78);
        assert_eq!(&bytes[0x40..], &elf.concatenate_programs());
    }

    #[test]
    fn a_segment_past_the_length_grows_the_executable() {
        let signed_blob = signed_blob_factory().write_chunk(0x1E, &[0, 0x90]);
        let header = Header::try_from(&signed_blob).unwrap();
        let elf = Elf::try_from((&signed_blob, &header)).unwrap();
        let segment = segment_factory();
        let executable = Executable::try_from((&header, &elf)).unwrap();

        let executable = executable
            .try_write_segment(&segment, &[0xAB; 0x20])
            .unwrap();

        let bytes = Vec::from(executable);
        assert_eq!(bytes.len(), 0xA0);
        assert_eq!(&bytes[0x80..], &[0xAB; 0x20]);
    }
}
