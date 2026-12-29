mod error;

pub mod adapters;
pub mod composition;
pub mod contents;
pub mod extraction;
pub mod inspection;

pub use error::ArchiveError;

use crate::archives::adapters::ArchiveAdapters;
use crate::archives::composition::Composition;
use crate::archives::contents::Contents;
use crate::archives::extraction::Extraction;
use crate::archives::inspection::Inspection;
use crate::file::File;
use crate::port::compression::Compression;
use crate::port::path_digest::PathDigest;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::{Query, SynchronousQueryHandler};
use sony_core_archive::Archive;
use sony_core_archive::block::Block;
use sony_core_archive::entry::Entry;
use sony_core_archive::file_path::FilePath;
use sony_core_archive::manifest::Manifest;
use sony_core_archive::record::Record;
use sony_core_archive::record::digest::Digest;
use sony_core_blob::Blob;

#[derive(Clone, Debug)]
pub struct Archives<Adapters: ArchiveAdapters> {
    path_digest: Adapters::PathDigest,
    compression: Adapters::Compression,
}

impl<Adapters: ArchiveAdapters> Layer for Archives<Adapters> {
    type Layer = ApplicationLayer;
}

impl<Adapters: ArchiveAdapters> ApplicationService for Archives<Adapters> {}

impl<Adapters: ArchiveAdapters> Archives<Adapters> {
    fn compute_digest(&self, path: &FilePath) -> Digest {
        let digest = self.path_digest.compute_digest(path.letters());
        Digest::from(digest)
    }

    fn try_unpack_block(&self, index: usize, block: Block) -> Result<Vec<u8>, ArchiveError> {
        if !block.has_packing() {
            return Ok(Vec::from(block));
        }
        let length = block.unpacked_length();
        let bytes = self.compression.try_unpack_bytes(block.bytes(), length)?;
        let byte_count = bytes.len();
        if byte_count != length {
            return Err(ArchiveError::UnpackedLength {
                index,
                byte_count,
                length,
            });
        }
        Ok(bytes)
    }

    fn try_unpack_record(
        &self,
        archive: &Archive,
        record: &Record,
    ) -> Result<Vec<u8>, ArchiveError> {
        let length = record.file_length();
        let mut bytes = Vec::new();
        let mut block_index = record.first_block();
        while bytes.len() < length {
            let remnant_length = length - bytes.len();
            let block = archive.try_read_block(block_index, remnant_length)?;
            let chunk = self.try_unpack_block(block_index, block)?;
            bytes.extend(chunk);
            block_index += 1;
        }
        Ok(bytes)
    }

    fn compose_entry(&self, digest: Digest, bytes: &[u8]) -> Entry {
        let mut blocks = Vec::new();
        for chunk in bytes.chunks(Archive::BLOCK) {
            let packing = self.compression.pack_bytes(chunk);
            let block = Block::from((chunk, packing));
            blocks.push(block);
        }
        Entry::from((digest, bytes.len(), blocks))
    }
}

impl<Adapters: ArchiveAdapters> From<(Adapters::PathDigest, Adapters::Compression)>
    for Archives<Adapters>
{
    fn from((path_digest, compression): (Adapters::PathDigest, Adapters::Compression)) -> Self {
        Self {
            path_digest,
            compression,
        }
    }
}

impl<Adapters: ArchiveAdapters> SynchronousQueryHandler<Inspection> for Archives<Adapters> {
    fn resolve_query(&self, inspection: Inspection) -> <Inspection as Query>::Output {
        let blob = Blob::from(Vec::from(inspection));
        let archive = Archive::try_from(blob)?;
        let record = archive.try_read_manifest_record()?;
        let manifest_bytes = self.try_unpack_record(&archive, record)?;
        let manifest_blob = Blob::from(manifest_bytes);
        let manifest = archive.try_read_manifest(&manifest_blob)?;
        Ok(Contents::from((archive, manifest)))
    }
}

impl<Adapters: ArchiveAdapters> SynchronousQueryHandler<Extraction<'_>> for Archives<Adapters> {
    fn resolve_query(&self, extraction: Extraction<'_>) -> <Extraction<'_> as Query>::Output {
        let contents = extraction.contents();
        let archive = contents.archive();
        let record_index = extraction.index().saturating_add(1);
        let path = contents.manifest().try_select_path(record_index)?;
        let digest = self.compute_digest(path);
        let record = archive.try_select_record(record_index, path, &digest)?;
        let bytes = self.try_unpack_record(archive, record)?;
        let letters = path.letters().to_string();
        Ok(File::from((letters, bytes)))
    }
}

impl<Adapters: ArchiveAdapters> SynchronousQueryHandler<Composition> for Archives<Adapters> {
    fn resolve_query(&self, composition: Composition) -> <Composition as Query>::Output {
        let mut paths = Vec::new();
        let mut file_entries = Vec::new();
        for file in composition.files() {
            let path = FilePath::try_from(file.path())?;
            let digest = self.compute_digest(&path);
            let entry = self.compose_entry(digest, file.bytes());
            paths.push(path);
            file_entries.push(entry);
        }
        let manifest = Manifest::from(paths);
        let manifest_blob = Blob::from(&manifest);
        let manifest_digest = Digest::default();
        let manifest_entry = self.compose_entry(manifest_digest, manifest_blob.bytes());
        let mut entries = vec![manifest_entry];
        entries.extend(file_entries);
        let archive = Archive::from(entries);
        let blob = Blob::from(archive);
        Ok(Vec::from(blob))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::archives::adapters::tests::helper::Adapters;
    use crate::port::compression;
    use crate::port::path_digest;

    mod fixture {
        use super::*;

        pub(super) fn archives_factory() -> Archives<Adapters> {
            let path_digest = path_digest::tests::helper::PathDigest;
            let compression = compression::tests::helper::Compression;
            Archives::from((path_digest, compression))
        }

        pub(super) fn files_factory() -> Vec<File> {
            let mut bytes = vec![1; Archive::BLOCK];
            bytes.extend([2, 3, 4]);
            vec![
                File::from((String::from("one.pak"), bytes)),
                File::from((String::from("build/empty.bin"), Vec::new())),
            ]
        }

        pub(super) fn archive_factory() -> Vec<u8> {
            let archives = archives_factory();
            let composition = Composition::from(files_factory());
            archives.resolve_query(composition).unwrap()
        }
    }

    #[test]
    fn the_files_of_a_composition_come_out_of_its_archive() {
        let archives = fixture::archives_factory();
        let inspection = Inspection::from(fixture::archive_factory());
        let contents = archives.resolve_query(inspection).unwrap();

        let files: Vec<File> = (0..contents.file_count())
            .map(|index| Extraction::from((&contents, index)))
            .map(|extraction| archives.resolve_query(extraction).unwrap())
            .collect();

        assert_eq!(files, fixture::files_factory());
    }

    #[test]
    fn a_raw_block_that_begins_like_a_packing_comes_out_of_its_archive() {
        let archives = fixture::archives_factory();
        let mut bytes = [0x78, 0xDA].repeat(Archive::BLOCK / 2);
        bytes.extend([0x78, 0xDA, 1]);
        let file = File::from((String::from("one.pak"), bytes));
        let composition = Composition::from(vec![file.clone()]);
        let archive = archives.resolve_query(composition).unwrap();
        let contents = archives.resolve_query(Inspection::from(archive)).unwrap();

        let file_copy = archives.resolve_query(Extraction::from((&contents, 0)));

        assert_eq!(file_copy, Ok(file));
    }

    #[test]
    fn a_composition_with_a_path_that_is_no_path_is_an_error() {
        let archives = fixture::archives_factory();
        let file = File::from((String::from("/one.pak"), Vec::new()));
        let composition = Composition::from(vec![file]);

        let archive = archives.resolve_query(composition);

        let letters = String::from("/one.pak");
        assert_eq!(archive.unwrap_err(), ArchiveError::FilePath { letters });
    }

    #[test]
    fn a_file_of_another_format_is_an_error() {
        let archives = fixture::archives_factory();
        let inspection = Inspection::from(b"PSAF".to_vec());

        let contents = archives.resolve_query(inspection);

        let magic = b"PSAF".to_vec();
        assert_eq!(contents.unwrap_err(), ArchiveError::Magic { magic });
    }

    #[test]
    fn an_archive_whose_earliest_record_has_a_digest_is_an_error() {
        let archives = fixture::archives_factory();
        let mut archive = fixture::archive_factory();
        archive[0x20] = 1;

        let contents = archives.resolve_query(Inspection::from(archive));

        let letters = String::new();
        assert_eq!(contents.unwrap_err(), ArchiveError::Digest { letters });
    }

    #[test]
    fn a_manifest_longer_than_its_record_states_is_an_error() {
        let archives = fixture::archives_factory();
        let mut archive = fixture::archive_factory();
        archive[0x38] = 22;

        let contents = archives.resolve_query(Inspection::from(archive));

        let error = ArchiveError::BlockLength {
            index: 0,
            byte_count: 23,
            length: 22,
        };
        assert_eq!(contents.unwrap_err(), error);
    }

    #[test]
    fn a_manifest_that_names_too_few_files_is_an_error() {
        let archives = fixture::archives_factory();
        let mut archive = fixture::archive_factory();
        archive[0x87] = b'x';

        let contents = archives.resolve_query(Inspection::from(archive));

        let count: usize = 1;
        assert_eq!(contents.unwrap_err(), ArchiveError::Manifest { count });
    }

    #[test]
    fn a_file_that_reaches_past_the_blocks_is_an_error() {
        let archives = fixture::archives_factory();
        let mut archive = fixture::archive_factory();
        archive[0x74] = 1;
        let contents = archives.resolve_query(Inspection::from(archive)).unwrap();

        let file = archives.resolve_query(Extraction::from((&contents, 1)));

        let index: usize = 3;
        assert_eq!(file.unwrap_err(), ArchiveError::Block { index });
    }

    #[test]
    fn a_block_that_unpacks_to_too_few_bytes_is_an_error() {
        let archives = fixture::archives_factory();
        let mut archive = fixture::archive_factory();
        archive[0x9E] = 0;
        let contents = archives.resolve_query(Inspection::from(archive)).unwrap();

        let file = archives.resolve_query(Extraction::from((&contents, 0)));

        let error = ArchiveError::UnpackedLength {
            index: 1,
            byte_count: 0,
            length: Archive::BLOCK,
        };
        assert_eq!(file.unwrap_err(), error);
    }

    #[test]
    fn an_index_without_a_file_is_an_error() {
        let archives = fixture::archives_factory();
        let inspection = Inspection::from(fixture::archive_factory());
        let contents = archives.resolve_query(inspection).unwrap();
        let extraction = Extraction::from((&contents, 2));

        let file = archives.resolve_query(extraction);

        let count: usize = 3;
        assert_eq!(file.unwrap_err(), ArchiveError::Manifest { count });
    }

    #[test]
    fn a_record_with_the_digest_of_another_path_is_an_error() {
        let archives = fixture::archives_factory();
        let mut archive = fixture::archive_factory();
        archive[0x3E] ^= 1;
        let contents = archives.resolve_query(Inspection::from(archive)).unwrap();
        let extraction = Extraction::from((&contents, 0));

        let file = archives.resolve_query(extraction);

        let letters = String::from("one.pak");
        assert_eq!(file.unwrap_err(), ArchiveError::Digest { letters });
    }

    #[test]
    fn a_block_that_does_not_unpack_is_an_error() {
        let archives = fixture::archives_factory();
        let archive = fixture::archive_factory();
        let packing_offset = archive.len() - 13;
        let mut archive = archive;
        archive[packing_offset + 7] = 2;
        let contents = archives.resolve_query(Inspection::from(archive)).unwrap();
        let extraction = Extraction::from((&contents, 0));

        let file = archives.resolve_query(extraction);

        let byte_count: usize = 10;
        assert_eq!(file.unwrap_err(), ArchiveError::Packing { byte_count });
    }

    #[test]
    fn a_composition_without_files_reads_back_as_an_archive_without_files() {
        let archives = fixture::archives_factory();
        let composition = Composition::from(Vec::new());

        let archive = archives.resolve_query(composition).unwrap();

        let contents = archives.resolve_query(Inspection::from(archive)).unwrap();
        assert_eq!(contents.file_count(), 0);
    }
}
