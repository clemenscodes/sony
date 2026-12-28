mod error;

pub use error::HeaderError;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_blob::Blob;
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Header {
    revision: u16,
    program: u32,
    metadata_offset: usize,
    length: usize,
    executable_length: usize,
    elf_offset: usize,
    programs_offset: usize,
    sections_offset: usize,
    control_offset: usize,
    control_length: usize,
}

impl Layer for Header {
    type Layer = DomainLayer;
}

impl ValueObject for Header {}

impl Header {
    pub(crate) const LENGTH: usize = 0x20;

    const MAGIC: [u8; 4] = *b"SCE\0";
    const CEILING: usize = 0x80;

    pub(crate) fn revision(&self) -> u16 {
        self.revision
    }

    pub(crate) fn program(&self) -> u32 {
        self.program
    }

    pub(crate) fn metadata_offset(&self) -> usize {
        self.metadata_offset
    }

    pub(crate) fn length(&self) -> usize {
        self.length
    }

    pub(crate) fn executable_length(&self) -> usize {
        self.executable_length
    }

    pub(crate) fn elf_offset(&self) -> usize {
        self.elf_offset
    }

    pub(crate) fn programs_offset(&self) -> usize {
        self.programs_offset
    }

    pub(crate) fn sections_offset(&self) -> usize {
        self.sections_offset
    }

    pub(crate) fn control_offset(&self) -> usize {
        self.control_offset
    }

    pub(crate) fn control_length(&self) -> usize {
        self.control_length
    }
}

impl TryFrom<&Blob> for Header {
    type Error = HeaderError;

    fn try_from(signed_blob: &Blob) -> Result<Self, Self::Error> {
        let magic = signed_blob.bytes().get(..Self::MAGIC.len());
        let magic = magic.unwrap_or_default();
        if magic != Self::MAGIC {
            let magic = magic.to_vec();
            return Err(HeaderError::Magic { magic });
        }
        let header_bytes = signed_blob.try_read_chunk(0, Self::CEILING)?;
        let revision: Field<2> = Field::from(&header_bytes[0x08..0x0A]);
        let revision = u16::from(revision);
        let metadata_offset: Field<4> = Field::from(&header_bytes[0x0C..0x10]);
        let metadata_offset = usize::from(metadata_offset);
        let length: Field<8> = Field::from(&header_bytes[0x10..0x18]);
        let length = usize::from(length);
        let executable_length: Field<8> = Field::from(&header_bytes[0x18..0x20]);
        let executable_length = usize::from(executable_length);
        let elf_offset: Field<8> = Field::from(&header_bytes[0x30..0x38]);
        let elf_offset = usize::from(elf_offset);
        let programs_offset: Field<8> = Field::from(&header_bytes[0x38..0x40]);
        let programs_offset = usize::from(programs_offset);
        let sections_offset: Field<8> = Field::from(&header_bytes[0x40..0x48]);
        let sections_offset = usize::from(sections_offset);
        let control_offset: Field<8> = Field::from(&header_bytes[0x58..0x60]);
        let control_offset = usize::from(control_offset);
        let control_length: Field<8> = Field::from(&header_bytes[0x60..0x68]);
        let control_length = usize::from(control_length);
        let program: Field<4> = Field::from(&header_bytes[0x7C..0x80]);
        let program = u32::from(program);
        Ok(Self {
            revision,
            program,
            metadata_offset,
            length,
            executable_length,
            elf_offset,
            programs_offset,
            sections_offset,
            control_offset,
            control_length,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elf::tests::fixture::signed_blob_factory;

    #[test]
    fn a_header_is_read_field_for_field() {
        let signed_blob = signed_blob_factory();

        let header = Header::try_from(&signed_blob).unwrap();

        assert_eq!(header.revision(), 1);
        assert_eq!(header.program(), 8);
        assert_eq!(header.metadata_offset(), 0x100);
        assert_eq!(header.length(), 0x1D0);
        assert_eq!(header.executable_length(), 0x200);
        assert_eq!(header.elf_offset(), 0x200);
        assert_eq!(header.programs_offset(), 0x240);
        assert_eq!(header.sections_offset(), 0x380);
        assert_eq!(header.control_offset(), 0);
        assert_eq!(header.control_length(), 0);
    }

    #[test]
    fn another_magic_is_an_error() {
        let signed_blob = Blob::from(b"\x7FELF".as_slice());

        let header = Header::try_from(&signed_blob);

        let magic = b"\x7FELF".to_vec();
        assert_eq!(header.unwrap_err(), HeaderError::Magic { magic });
    }

    #[test]
    fn a_file_shorter_than_a_header_is_an_error() {
        let signed_blob = Blob::from(b"SCE\0".as_slice());

        let header = Header::try_from(&signed_blob);

        let byte_count: usize = 4;
        assert_eq!(header.unwrap_err(), HeaderError::Length { byte_count });
    }
}
