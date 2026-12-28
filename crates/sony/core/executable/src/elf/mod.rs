pub mod table;

mod program;

use crate::elf::program::Program;
use crate::header::Header;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_blob::{Blob, BlobError};
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Elf {
    header: Field<{ Elf::LENGTH }>,
    programs: Vec<Program>,
}

impl Layer for Elf {
    type Layer = DomainLayer;
}

impl ValueObject for Elf {}

impl Elf {
    const LENGTH: usize = 0x40;

    pub(crate) fn header_bytes(&self) -> &[u8; Self::LENGTH] {
        self.header.bytes()
    }

    pub(crate) fn read_programs_offset(&self) -> usize {
        let programs_offset: Field<8> = Field::from(&self.header_bytes()[0x20..0x28]);
        usize::from(programs_offset)
    }

    pub(crate) fn concatenate_programs(&self) -> Vec<u8> {
        self.programs
            .iter()
            .flat_map(Program::bytes)
            .copied()
            .collect()
    }

    pub(crate) fn maybe_program(&self, index: usize) -> Option<&Program> {
        self.programs.get(index)
    }
}

impl TryFrom<(&Blob, &Header)> for Elf {
    type Error = BlobError;

    fn try_from((signed_blob, header): (&Blob, &Header)) -> Result<Self, Self::Error> {
        let elf_header: Field<{ Elf::LENGTH }> = signed_blob.try_read_field(header.elf_offset())?;
        let program_count: Field<2> = Field::from(&elf_header.bytes()[0x38..0x3A]);
        let program_count = usize::from(program_count);
        let mut programs = Vec::with_capacity(program_count);
        for index in 0..program_count {
            let programs_offset = header.programs_offset();
            let offset = programs_offset.saturating_add(index * Program::LENGTH);
            let field = signed_blob.try_read_field(offset)?;
            let program = Program::from(field);
            programs.push(program);
        }
        let header = elf_header;
        Ok(Self { header, programs })
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) mod fixture {
        use super::*;

        pub(crate) fn signed_blob_factory() -> Blob {
            Blob::from([0; 0x400].as_slice())
                .write_chunk(0x000, b"SCE\0")
                .write_chunk(0x008, &[0, 1])
                .write_chunk(0x00C, &[0, 0, 1, 0])
                .write_chunk(0x010, &[0, 0, 0, 0, 0, 0, 1, 0xD0])
                .write_chunk(0x018, &[0, 0, 0, 0, 0, 0, 2, 0])
                .write_chunk(0x030, &[0, 0, 0, 0, 0, 0, 2, 0])
                .write_chunk(0x038, &[0, 0, 0, 0, 0, 0, 2, 0x40])
                .write_chunk(0x040, &[0, 0, 0, 0, 0, 0, 3, 0x80])
                .write_chunk(0x07C, &[0, 0, 0, 8])
                .write_chunk(0x220, &[0, 0, 0, 0, 0, 0, 0, 0x40])
                .write_chunk(0x228, &[0, 0, 0, 0, 0, 0, 0, 0xC0])
                .write_chunk(0x238, &[0, 1, 0, 0x10, 0, 2])
                .write_chunk(0x248, &[0, 0, 0, 0, 0, 0, 0, 0x80])
                .write_chunk(0x260, &[0, 0, 0, 0, 0, 0, 0, 0x20])
                .write_chunk(0x300, &[0xAB; 0x20])
                .write_chunk(0x380, &[0x5A])
        }
    }

    #[test]
    fn an_elf_has_the_programs_its_header_counts() {
        let signed_blob = fixture::signed_blob_factory();
        let header = Header::try_from(&signed_blob).unwrap();

        let elf = Elf::try_from((&signed_blob, &header)).unwrap();

        let program = elf.maybe_program(0).unwrap();
        assert_eq!(elf.read_programs_offset(), 0x40);
        assert_eq!(program.offset(), 0x80);
        assert_eq!(program.length(), 0x20);
        assert_eq!(elf.maybe_program(1), None);
    }

    #[test]
    fn a_header_past_the_end_of_the_file_is_an_error() {
        let signed_blob = fixture::signed_blob_factory().write_chunk(0x36, &[3, 0xF0]);
        let header = Header::try_from(&signed_blob).unwrap();

        let elf = Elf::try_from((&signed_blob, &header));

        let byte_count: usize = 0x400;
        assert_eq!(elf.unwrap_err(), BlobError::Length { byte_count });
    }

    #[test]
    fn a_program_past_the_end_of_the_file_is_an_error() {
        let signed_blob = fixture::signed_blob_factory().write_chunk(0x3E, &[3, 0xF0]);
        let header = Header::try_from(&signed_blob).unwrap();

        let elf = Elf::try_from((&signed_blob, &header));

        let byte_count: usize = 0x400;
        assert_eq!(elf.unwrap_err(), BlobError::Length { byte_count });
    }
}
