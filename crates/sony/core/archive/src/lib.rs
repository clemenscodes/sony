#![no_std]

extern crate alloc;

mod error;

pub mod block;
pub mod entry;
pub mod file_path;
pub mod header;
pub mod manifest;
pub mod record;

pub use error::ArchiveError;

use crate::block::Block;
use crate::entry::Entry;
use crate::file_path::FilePath;
use crate::header::Header;
use crate::manifest::{Manifest, ManifestError};
use crate::record::Record;
use crate::record::digest::Digest;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_blob::{Blob, BlobError};
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Archive {
    header: Header,
    records: Vec<Record>,
    block_offsets: Vec<usize>,
    blob: Blob,
}

impl Layer for Archive {
    type Layer = DomainLayer;
}

impl ValueObject for Archive {}

impl Archive {
    pub const BLOCK: usize = Header::BLOCK;

    const MANIFEST: usize = 0;

    pub fn try_read_manifest_record(&self) -> Result<&Record, ArchiveError> {
        let record = self.try_read_record(Self::MANIFEST)?;
        if record.digest() != &Digest::default() {
            let letters = String::new();
            return Err(ArchiveError::Digest { letters });
        }
        Ok(record)
    }

    pub fn try_read_manifest(&self, blob: &Blob) -> Result<Manifest, ArchiveError> {
        let manifest = Manifest::try_from(blob)?;
        let count = manifest.count();
        if count != self.records.len().saturating_sub(1) {
            let error = ManifestError::Manifest { count };
            return Err(ArchiveError::from(error));
        }
        Ok(manifest)
    }

    pub fn try_select_record(
        &self,
        index: usize,
        path: &FilePath,
        digest: &Digest,
    ) -> Result<&Record, ArchiveError> {
        let record = self.try_read_record(index)?;
        let letters = path.letters().to_string();
        if record.digest() != digest {
            return Err(ArchiveError::Digest { letters });
        }
        let block_offset = self.block_offsets.get(record.first_block());
        if block_offset != Some(&record.offset()) {
            return Err(ArchiveError::FirstBlock { letters });
        }
        Ok(record)
    }

    pub fn try_read_block(&self, index: usize, length: usize) -> Result<Block, ArchiveError> {
        let block_range = self.block_offsets.get(index..index + 2);
        let Some(&[offset, block_end]) = block_range else {
            return Err(ArchiveError::Block { index });
        };
        let unpacked_length = length.min(self.header.block_length());
        let byte_count = block_end - offset;
        if byte_count > unpacked_length {
            let length = unpacked_length;
            return Err(ArchiveError::BlockLength {
                index,
                byte_count,
                length,
            });
        }
        let chunk = &self.blob.bytes()[offset..block_end];
        Ok(Block::from((chunk.to_vec(), unpacked_length)))
    }

    fn try_read_record(&self, index: usize) -> Result<&Record, ArchiveError> {
        let count = index;
        let error = ManifestError::Manifest { count };
        let record = self.records.get(index);
        record.ok_or(ArchiveError::from(error))
    }

    fn try_read_records(header: &Header, archive: &Blob) -> Result<Vec<Record>, BlobError> {
        let mut records = Vec::new();
        for index in 0..header.count() {
            let offset = Header::LENGTH + index * header.record_length();
            let field: Field<{ Record::LENGTH }> = archive.try_read_field(offset)?;
            let record = Record::from(&field);
            records.push(record);
        }
        Ok(records)
    }

    fn try_read_offsets(header: &Header, archive: &Blob) -> Result<Vec<usize>, ArchiveError> {
        let byte_count = archive.length();
        let table_offset = Header::LENGTH + header.count() * header.record_length();
        let contents_offset = header.contents_offset();
        let table = archive.bytes().get(table_offset..contents_offset);
        let Some(table) = table else {
            return Err(ArchiveError::Length { byte_count });
        };
        let field_length = Header::compute_field_length(header.block_length());
        let mut offset = contents_offset;
        let mut block_offsets = Vec::from([offset]);
        for length_bytes in table.chunks_exact(field_length) {
            let field: Field<8> = Field::from(length_bytes);
            offset += match usize::from(field) {
                0 => header.block_length(),
                length => length,
            };
            if offset > byte_count {
                return Err(ArchiveError::Length { byte_count });
            }
            block_offsets.push(offset);
        }
        Ok(block_offsets)
    }
}

impl TryFrom<Blob> for Archive {
    type Error = ArchiveError;

    fn try_from(blob: Blob) -> Result<Self, Self::Error> {
        let header = Header::try_from(&blob)?;
        let records = Self::try_read_records(&header, &blob)?;
        let block_offsets = Self::try_read_offsets(&header, &blob)?;
        Ok(Self {
            header,
            records,
            block_offsets,
            blob,
        })
    }
}

impl From<Vec<Entry>> for Archive {
    fn from(entries: Vec<Entry>) -> Self {
        let block_count: usize = entries.iter().map(Entry::block_count).sum();
        let header = Header::from((entries.len(), block_count));
        let mut offset = header.contents_offset();
        let mut block_offsets = Vec::from([offset]);
        let mut records = Vec::with_capacity(entries.len());
        let mut record_bytes = Vec::new();
        let mut length_bytes = Vec::new();
        let mut contents = Vec::new();
        for entry in &entries {
            let first_block = block_offsets.len() - 1;
            let record = Record::from((*entry.digest(), first_block, entry.length(), offset));
            record_bytes.extend(<[u8; Record::LENGTH]>::from(&record));
            records.push(record);
            for block in entry.blocks() {
                let length = Field::from(block.length() % Self::BLOCK);
                let length: Field<{ Header::FIELD_LENGTH }> = length;
                length_bytes.extend(length.bytes());
                contents.extend_from_slice(block.bytes());
                offset += block.length();
                block_offsets.push(offset);
            }
        }
        let header_bytes = <[u8; Header::LENGTH]>::from(&header);
        let bytes = [
            header_bytes.as_slice(),
            &record_bytes,
            &length_bytes,
            &contents,
        ]
        .concat();
        let blob = Blob::from(bytes);
        Self {
            header,
            records,
            block_offsets,
            blob,
        }
    }
}

impl From<Archive> for Blob {
    fn from(archive: Archive) -> Self {
        archive.blob
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    mod fixture {
        use super::*;

        pub(super) fn archive_factory() -> Archive {
            let manifest_block = Block::from((b"one.pak".to_vec(), 7));
            let manifest_entry = Entry::from((Digest::default(), 7, vec![manifest_block]));
            let digest = Digest::from([7; Digest::LENGTH]);
            let blocks = vec![
                Block::from((vec![0x78; Archive::BLOCK], Archive::BLOCK)),
                Block::from((vec![0x78; 3], 3)),
            ];
            let entry = Entry::from((digest, Archive::BLOCK + 3, blocks));
            Archive::from(vec![manifest_entry, entry])
        }

        pub(super) fn path_factory() -> FilePath {
            FilePath::try_from("one.pak").unwrap()
        }
    }

    #[test]
    fn an_archive_goes_out_to_bytes_and_comes_back_the_same() {
        let archive = fixture::archive_factory();

        let blob = Blob::from(archive.clone());

        let archive_copy = Archive::try_from(blob).unwrap();
        assert_eq!(archive_copy, archive);
    }

    #[test]
    fn a_block_has_the_bytes_between_its_offset_and_the_next() {
        let archive = fixture::archive_factory();

        let block = archive.try_read_block(2, 3).unwrap();

        assert_eq!(block.bytes(), &[0x78; 3]);
        assert!(!block.has_packing());
    }

    #[test]
    fn a_block_with_a_length_of_zero_is_an_unpacked_one() {
        let blob = Blob::from(fixture::archive_factory());
        let length_bytes = blob.bytes()[0x5E..0x60].to_vec();
        let archive = Archive::try_from(blob).unwrap();

        let block = archive.try_read_block(1, Archive::BLOCK + 3).unwrap();

        assert_eq!(length_bytes, [0, 0]);
        assert_eq!(block.bytes(), &[0x78; Archive::BLOCK]);
        assert!(!block.has_packing());
    }

    #[test]
    fn a_block_shorter_than_its_part_of_the_file_has_packing() {
        let archive = fixture::archive_factory();

        let block = archive.try_read_block(2, 4).unwrap();

        assert!(block.has_packing());
        assert_eq!(block.unpacked_length(), 4);
    }

    #[test]
    fn a_block_longer_than_its_part_of_the_file_is_an_error() {
        let archive = fixture::archive_factory();

        let block = archive.try_read_block(2, 2);

        let error = ArchiveError::BlockLength {
            index: 2,
            byte_count: 3,
            length: 2,
        };
        assert_eq!(block.unwrap_err(), error);
    }

    #[test]
    fn a_block_the_archive_does_not_have_is_an_error() {
        let archive = fixture::archive_factory();

        let block = archive.try_read_block(3, 1);

        let index: usize = 3;
        assert_eq!(block.unwrap_err(), ArchiveError::Block { index });
    }

    #[test]
    fn the_record_of_the_manifest_has_a_digest_of_zeroes() {
        let archive = fixture::archive_factory();

        let record = archive.try_read_manifest_record().unwrap();

        assert_eq!(record.file_length(), 7);
    }

    #[test]
    fn an_archive_whose_earliest_record_has_a_digest_is_an_error() {
        let digest = Digest::from([7; Digest::LENGTH]);
        let entry = Entry::from((digest, 0, Vec::new()));
        let archive = Archive::from(vec![entry]);

        let record = archive.try_read_manifest_record();

        let letters = String::new();
        assert_eq!(record.unwrap_err(), ArchiveError::Digest { letters });
    }

    #[test]
    fn an_archive_without_a_record_has_no_manifest() {
        let archive = Archive::from(Vec::new());

        let record = archive.try_read_manifest_record();

        let error = ManifestError::Manifest { count: 0 };
        assert_eq!(record.unwrap_err(), ArchiveError::from(error));
    }

    #[test]
    fn a_manifest_names_every_file_of_the_archive() {
        let archive = fixture::archive_factory();
        let blob = Blob::from(b"one.pak".as_slice());

        let manifest = archive.try_read_manifest(&blob).unwrap();

        assert_eq!(manifest.count(), 1);
    }

    #[test]
    fn a_manifest_that_names_too_many_files_is_an_error() {
        let archive = fixture::archive_factory();
        let blob = Blob::from(b"one.pak\ntwo.pak".as_slice());

        let manifest = archive.try_read_manifest(&blob);

        let error = ManifestError::Manifest { count: 2 };
        assert_eq!(manifest.unwrap_err(), ArchiveError::from(error));
    }

    #[test]
    fn a_manifest_that_names_no_path_is_an_error() {
        let archive = fixture::archive_factory();
        let blob = Blob::from(b"/one.pak".as_slice());

        let manifest = archive.try_read_manifest(&blob);

        assert!(manifest.is_err());
    }

    #[test]
    fn a_record_is_selected_by_the_digest_of_its_path() {
        let archive = fixture::archive_factory();
        let path = fixture::path_factory();
        let digest = Digest::from([7; Digest::LENGTH]);

        let record = archive.try_select_record(1, &path, &digest).unwrap();

        assert_eq!(record.first_block(), 1);
        assert_eq!(record.file_length(), Archive::BLOCK + 3);
    }

    #[test]
    fn a_record_with_the_digest_of_another_path_is_an_error() {
        let archive = fixture::archive_factory();
        let path = fixture::path_factory();
        let digest = Digest::from([8; Digest::LENGTH]);

        let record = archive.try_select_record(1, &path, &digest);

        let letters = String::from("one.pak");
        assert_eq!(record.unwrap_err(), ArchiveError::Digest { letters });
    }

    #[test]
    fn a_record_whose_offset_is_not_that_of_its_block_is_an_error() {
        let archive = fixture::archive_factory();
        let blob = Blob::from(archive).write_chunk(0x20 + 30 + 29, &[0]);
        let archive = Archive::try_from(blob).unwrap();
        let path = fixture::path_factory();
        let digest = Digest::from([7; Digest::LENGTH]);

        let record = archive.try_select_record(1, &path, &digest);

        let letters = String::from("one.pak");
        assert_eq!(record.unwrap_err(), ArchiveError::FirstBlock { letters });
    }

    #[test]
    fn an_index_past_the_records_is_an_error() {
        let archive = fixture::archive_factory();
        let path = fixture::path_factory();
        let digest = Digest::default();

        let record = archive.try_select_record(9, &path, &digest);

        let error = ManifestError::Manifest { count: 9 };
        assert_eq!(record.unwrap_err(), ArchiveError::from(error));
    }

    #[test]
    fn an_archive_that_ends_inside_its_records_is_an_error() {
        let archive = Blob::from(fixture::archive_factory());
        let blob = Blob::from(&archive.bytes()[..40]);

        let archive = Archive::try_from(blob);

        let byte_count: usize = 40;
        assert_eq!(archive.unwrap_err(), ArchiveError::Length { byte_count });
    }

    #[test]
    fn an_archive_whose_contents_begin_inside_its_records_is_an_error() {
        let blob = Blob::from(fixture::archive_factory()).write_chunk(0x0C, &[0, 0, 0, 0x20]);
        let byte_count = blob.length();

        let archive = Archive::try_from(blob);

        assert_eq!(archive.unwrap_err(), ArchiveError::Length { byte_count });
    }

    #[test]
    fn an_archive_that_ends_before_a_block_is_an_error() {
        let archive = Blob::from(fixture::archive_factory());
        let byte_count = archive.length() - 1;
        let blob = Blob::from(&archive.bytes()[..byte_count]);

        let archive = Archive::try_from(blob);

        assert_eq!(archive.unwrap_err(), ArchiveError::Length { byte_count });
    }

    #[test]
    fn a_file_of_another_format_is_an_error() {
        let blob = Blob::from(b"PSAF".as_slice());

        let archive = Archive::try_from(blob);

        assert!(archive.is_err());
    }

    #[test]
    fn bytes_after_the_last_block_stay_in_the_archive_and_in_no_block() {
        let blob = Blob::from(fixture::archive_factory());
        let blob_end = blob.length();
        let blob = blob.write_chunk(blob_end, &[9; 5]);

        let archive = Archive::try_from(blob.clone()).unwrap();

        let block = archive.try_read_block(2, 3).unwrap();
        let error = ArchiveError::Block { index: 3 };
        assert_eq!(block.bytes(), &[0x78; 3]);
        assert_eq!(archive.try_read_block(3, 5).unwrap_err(), error);
        assert_eq!(Blob::from(archive), blob);
    }

    #[test]
    fn an_archive_whose_contents_begin_past_its_end_is_an_error() {
        let blob = Blob::from(b"PSAR\0\x01\0\x04zlib\0\0\xFF\xFF".as_slice())
            .write_chunk(0x10, &[0, 0, 0, 30, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]);

        let archive = Archive::try_from(blob);

        let byte_count: usize = 0x20;
        assert_eq!(archive.unwrap_err(), ArchiveError::Length { byte_count });
    }
}
