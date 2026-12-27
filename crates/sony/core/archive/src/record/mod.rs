mod digest;

pub(super) use digest::Digest;

use bytes::Integer;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default, Serialize, Deserialize,
)]
pub(super) struct Record {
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
    pub(super) const LENGTH: usize = 30;

    const FIRST_BLOCK: usize = 0x10;
    const FILE_LENGTH: usize = 0x14;
    const OFFSET: usize = 0x19;
    const FIRST_BLOCK_LENGTH: usize = 4;
    const FIELD_LENGTH: usize = 5;

    pub(super) fn digest(&self) -> &Digest {
        &self.digest
    }

    pub(super) fn first_block(&self) -> usize {
        self.first_block
    }

    pub(super) fn file_length(&self) -> usize {
        self.file_length
    }

    pub(super) fn offset(&self) -> usize {
        self.offset
    }
}

impl From<&Record> for [u8; Record::LENGTH] {
    fn from(record: &Record) -> Self {
        let mut bytes = [0; Record::LENGTH];
        let digest = <[u8; Digest::LENGTH]>::from(record.digest.bytes());
        bytes[..Digest::LENGTH].copy_from_slice(&digest);
        let first_block = (record.first_block as u32).to_be_bytes();
        bytes[Record::FIRST_BLOCK..Record::FIRST_BLOCK + Record::FIRST_BLOCK_LENGTH]
            .copy_from_slice(&first_block);
        let file_length = (record.file_length as u64).to_be_bytes();
        bytes[Record::FILE_LENGTH..Record::OFFSET]
            .copy_from_slice(&file_length[file_length.len() - Record::FIELD_LENGTH..]);
        let offset = (record.offset as u64).to_be_bytes();
        bytes[Record::OFFSET..Record::LENGTH]
            .copy_from_slice(&offset[offset.len() - Record::FIELD_LENGTH..]);
        bytes
    }
}

impl From<[u8; Record::LENGTH]> for Record {
    fn from(record_bytes: [u8; Record::LENGTH]) -> Self {
        let mut digest_bytes = [0; Digest::LENGTH];
        digest_bytes.copy_from_slice(&record_bytes[..Digest::LENGTH]);
        let digest = Digest::from(digest_bytes);
        let mut first_block = [0; Record::FIRST_BLOCK_LENGTH];
        let block_end = Self::FIRST_BLOCK + Record::FIRST_BLOCK_LENGTH;
        first_block.copy_from_slice(&record_bytes[Self::FIRST_BLOCK..block_end]);
        let mut file_length = [0; Record::FIELD_LENGTH];
        file_length.copy_from_slice(&record_bytes[Self::FILE_LENGTH..Self::OFFSET]);
        let mut offset = [0; Record::FIELD_LENGTH];
        offset.copy_from_slice(&record_bytes[Self::OFFSET..Self::LENGTH]);
        let first_block = Integer::from(first_block);
        let file_length = Integer::from(file_length);
        let offset = Integer::from(offset);
        let first_block = usize::from(first_block);
        let file_length = usize::from(file_length);
        let offset = usize::from(offset);
        Self {
            digest,
            first_block,
            file_length,
            offset,
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_path::FilePath;
    use serde_test::{Token, assert_tokens};

    #[test]
    fn the_record_the_store_wrote_for_its_one_file_is_read_field_for_field() {
        let mut record_bytes = [0; Record::LENGTH];
        let path = FilePath::try_from("net-patch9.bin").unwrap();
        let digest = Digest::from(&path);
        record_bytes[..Digest::LENGTH]
            .copy_from_slice(&<[u8; Digest::LENGTH]>::from(digest.bytes()));
        record_bytes[0x10..0x14].copy_from_slice(&u32::to_be_bytes(1));
        record_bytes[0x14..0x19].copy_from_slice(&[0x00, 0x00, 0x02, 0xAF, 0xF8]);
        record_bytes[0x19..0x1E].copy_from_slice(&[0x00, 0x00, 0x00, 0x00, 0x72]);

        let record = Record::from(record_bytes);

        assert_eq!(record.digest(), &digest);
        assert_eq!(record.first_block(), 1);
        assert_eq!(record.file_length(), 176120);
        assert_eq!(record.offset(), 114);
    }

    #[test]
    fn a_length_beyond_the_ceiling_of_four_bytes_is_read_out_of_five() {
        let mut record_bytes = [0; Record::LENGTH];
        record_bytes[0x14..0x19].copy_from_slice(&[0x01, 0x00, 0x00, 0x00, 0x00]);

        let record = Record::from(record_bytes);

        assert_eq!(record.file_length(), 4294967296);
    }

    #[test]
    fn an_offset_beyond_four_bytes_is_read_as_well_because_one_archive_is_that_long() {
        let mut record_bytes = [0; Record::LENGTH];
        record_bytes[0x19..0x1E].copy_from_slice(&[0x01, 0x4D, 0x92, 0xF7, 0x71]);

        let record = Record::from(record_bytes);

        assert_eq!(record.offset(), 5596444529);
    }

    #[test]
    fn a_record_goes_out_to_bytes_and_comes_back_the_same() {
        let path = FilePath::try_from("build/main/net.pak").unwrap();
        let digest = Digest::from(&path);
        let record = Record::from((digest, 7, 176120, 5596444529));

        let bytes = <[u8; Record::LENGTH]>::from(&record);

        let record_copy = Record::from(bytes);
        assert_eq!(record_copy, record);
    }

    #[test]
    fn the_record_of_the_manifest_names_nothing() {
        let record_bytes = [0; Record::LENGTH];

        let record = Record::from(record_bytes);

        assert!(record.digest().is_zero());
    }

    #[test]
    fn a_record_goes_out_and_comes_back_field_for_field() {
        let path = FilePath::try_from("net-patch9.bin").unwrap();
        let digest = Digest::from(&path);
        let first_block: usize = 1;
        let file_length: usize = 176120;
        let record = Record::from((digest, first_block, file_length, 114));

        let tokens = [
            Token::Struct {
                name: "Record",
                len: 4,
            },
            Token::Str("digest"),
            Token::Str("1AA7B23FF54BF508C1D86EAA35340A14"),
            Token::Str("first_block"),
            Token::U64(1),
            Token::Str("file_length"),
            Token::U64(176120),
            Token::Str("offset"),
            Token::U64(114),
            Token::StructEnd,
        ];

        assert_tokens(&record, &tokens);
    }
}
