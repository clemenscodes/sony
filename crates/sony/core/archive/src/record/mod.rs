pub mod digest;

use crate::record::digest::Digest;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Record {
    digest: Digest,
    first_block: usize,
    file_length: usize,
    offset: usize,
}

impl Layer for Record {
    type Layer = DomainLayer;
}

impl ValueObject for Record {}

impl Record {
    pub(crate) const LENGTH: usize = 30;

    pub fn first_block(&self) -> usize {
        self.first_block
    }

    pub fn file_length(&self) -> usize {
        self.file_length
    }

    pub(crate) fn digest(&self) -> &Digest {
        &self.digest
    }

    pub(crate) fn offset(&self) -> usize {
        self.offset
    }
}

impl From<(Digest, usize, usize, usize)> for Record {
    fn from((digest, first_block, file_length, offset): (Digest, usize, usize, usize)) -> Self {
        Self {
            digest,
            first_block,
            file_length,
            offset,
        }
    }
}

impl From<&Record> for [u8; Record::LENGTH] {
    fn from(record: &Record) -> Self {
        let first_block: Field<4> = Field::from(record.first_block);
        let file_length: Field<5> = Field::from(record.file_length);
        let offset: Field<5> = Field::from(record.offset);
        let mut bytes = [0; Record::LENGTH];
        bytes[0x00..0x10].copy_from_slice(record.digest.bytes());
        bytes[0x10..0x14].copy_from_slice(first_block.bytes());
        bytes[0x14..0x19].copy_from_slice(file_length.bytes());
        bytes[0x19..0x1E].copy_from_slice(offset.bytes());
        bytes
    }
}

impl From<&Field<{ Record::LENGTH }>> for Record {
    fn from(field: &Field<{ Record::LENGTH }>) -> Self {
        let record_bytes = field.bytes();
        let digest: Field<{ Digest::LENGTH }> = Field::from(&record_bytes[0x00..0x10]);
        let digest = Digest::from(*digest.bytes());
        let first_block: Field<4> = Field::from(&record_bytes[0x10..0x14]);
        let first_block = usize::from(first_block);
        let file_length: Field<5> = Field::from(&record_bytes[0x14..0x19]);
        let file_length = usize::from(file_length);
        let offset: Field<5> = Field::from(&record_bytes[0x19..0x1E]);
        let offset = usize::from(offset);
        Self {
            digest,
            first_block,
            file_length,
            offset,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_goes_out_to_bytes_and_comes_back_the_same() {
        let digest = Digest::from([7; Digest::LENGTH]);
        let record = Record::from((digest, 0x01020304, 0x0102030405, 0x0504030201));

        let bytes = <[u8; Record::LENGTH]>::from(&record);

        let field = Field::from(bytes.as_slice());
        assert_eq!(Record::from(&field), record);
        assert_eq!(&bytes[0x10..0x19], &[1, 2, 3, 4, 1, 2, 3, 4, 5]);
    }

    #[test]
    fn every_field_of_a_record_has_its_offset() {
        let digest = Digest::from([7; Digest::LENGTH]);
        let record = Record::from((digest, 0x01020304, 0x0506070809, 0x0A0B0C0D0E));

        let bytes = <[u8; Record::LENGTH]>::from(&record);

        let expectation = [
            7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 7, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12,
            13, 14,
        ];
        assert_eq!(bytes, expectation);
    }
}
