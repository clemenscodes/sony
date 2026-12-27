use crate::block;
use crate::header;
use crate::manifest;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ArchiveError {
    Length { bytes: usize },
    Packing { bytes: usize },
    Header { header: header::HeaderError },
    Block { block: block::BlockError },
    Manifest { manifest: manifest::ManifestError },
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length { bytes } => {
                write!(
                    formatter,
                    "[SONY] this file is {bytes} bytes and states it is longer."
                )
            }
            Self::Packing { bytes } => {
                write!(formatter, "[SONY] {bytes} packed bytes did not unpack.")
            }
            Self::Header { header } => fmt::Display::fmt(header, formatter),
            Self::Block { block } => fmt::Display::fmt(block, formatter),
            Self::Manifest { manifest } => fmt::Display::fmt(manifest, formatter),
        }
    }
}

impl error::Error for ArchiveError {}

impl From<header::HeaderError> for ArchiveError {
    fn from(header: header::HeaderError) -> Self {
        Self::Header { header }
    }
}

impl From<block::BlockError> for ArchiveError {
    fn from(block: block::BlockError) -> Self {
        Self::Block { block }
    }
}

impl From<manifest::ManifestError> for ArchiveError {
    fn from(manifest: manifest::ManifestError) -> Self {
        Self::Manifest { manifest }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::blob::Blob;

    #[test]
    fn a_file_that_is_no_archive_is_shown_as_the_header_states_it() {
        let magic = Blob::from(*b"PSAF");
        let header = header::HeaderError::Archive { magic };

        let error = ArchiveError::Header { header };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] an archive begins with PSAR and this one begins with PSAF."
        );
    }

    #[test]
    fn a_block_that_did_not_unpack_is_shown_as_the_block_states_it() {
        let bytes: usize = 5;
        let block = block::BlockError::Packing { bytes };

        let error = ArchiveError::Block { block };

        let error_text = error.to_string();
        assert_eq!(error_text, "[SONY] 5 packed bytes did not unpack.");
    }

    #[test]
    fn a_manifest_that_disagrees_with_the_records_is_shown_as_the_manifest_states_it() {
        let count: usize = 3;
        let manifest = manifest::ManifestError::Manifest { count };

        let error = ArchiveError::Manifest { manifest };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] the manifest of this archive names 3 files and the records value otherwise."
        );
    }

    #[test]
    fn packed_bytes_that_did_not_unpack_are_shown_with_how_many_there_were() {
        let bytes: usize = 5;

        let error = ArchiveError::Packing { bytes };

        let error_text = error.to_string();
        assert_eq!(error_text, "[SONY] 5 packed bytes did not unpack.");
    }

    #[test]
    fn an_error_of_a_block_reaches_the_archive_it_was_read_for() {
        let bytes: usize = 5;
        let block = block::BlockError::Packing { bytes };

        let error = ArchiveError::from(block);

        assert_eq!(error, ArchiveError::Block { block });
    }

    #[test]
    fn an_error_of_a_manifest_reaches_the_archive_it_was_read_for() {
        let count: usize = 3;
        let manifest = manifest::ManifestError::Manifest { count };

        let error = ArchiveError::from(manifest.clone());

        assert_eq!(error, ArchiveError::Manifest { manifest });
    }
}
