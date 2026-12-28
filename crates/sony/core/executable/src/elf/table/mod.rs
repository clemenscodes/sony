use crate::elf::Elf;
use crate::header::Header;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_blob::{Blob, BlobError};
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct SectionTable {
    offset: usize,
    bytes: Vec<u8>,
}

impl Layer for SectionTable {
    type Layer = DomainLayer;
}

impl ValueObject for SectionTable {}

impl SectionTable {
    pub(crate) fn offset(&self) -> usize {
        self.offset
    }

    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl TryFrom<(&Blob, &Header, &Elf)> for SectionTable {
    type Error = BlobError;

    fn try_from((signed_blob, header, elf): (&Blob, &Header, &Elf)) -> Result<Self, Self::Error> {
        if header.sections_offset() == 0 {
            return Ok(Self::default());
        }
        let header_bytes = elf.header_bytes();
        let offset: Field<8> = Field::from(&header_bytes[0x28..0x30]);
        let offset = usize::from(offset);
        let section_length: Field<2> = Field::from(&header_bytes[0x3A..0x3C]);
        let section_count: Field<2> = Field::from(&header_bytes[0x3C..0x3E]);
        let length = usize::from(section_length) * usize::from(section_count);
        let chunk = signed_blob.try_read_chunk(header.sections_offset(), length)?;
        let bytes = chunk.to_vec();
        Ok(Self { offset, bytes })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elf::tests::fixture::signed_blob_factory;

    #[test]
    fn a_table_has_the_offset_and_the_length_the_elf_states() {
        let signed_blob = signed_blob_factory();
        let header = Header::try_from(&signed_blob).unwrap();
        let elf = Elf::try_from((&signed_blob, &header)).unwrap();

        let section_table = SectionTable::try_from((&signed_blob, &header, &elf)).unwrap();

        assert_eq!(section_table.offset(), 0xC0);
        assert_eq!(section_table.bytes().len(), 0x20);
        assert_eq!(section_table.bytes()[0], 0x5A);
    }

    #[test]
    fn a_file_without_a_table_has_an_empty_table() {
        let signed_blob = signed_blob_factory().write_chunk(0x46, &[0, 0]);
        let header = Header::try_from(&signed_blob).unwrap();
        let elf = Elf::try_from((&signed_blob, &header)).unwrap();

        let section_table = SectionTable::try_from((&signed_blob, &header, &elf)).unwrap();

        assert_eq!(section_table, SectionTable::default());
    }

    #[test]
    fn a_table_past_the_end_of_the_file_is_an_error() {
        let signed_blob = signed_blob_factory().write_chunk(0x46, &[3, 0xF0]);
        let header = Header::try_from(&signed_blob).unwrap();
        let elf = Elf::try_from((&signed_blob, &header)).unwrap();

        let section_table = SectionTable::try_from((&signed_blob, &header, &elf));

        let byte_count: usize = 0x400;
        assert_eq!(section_table.unwrap_err(), BlobError::Length { byte_count });
    }
}
