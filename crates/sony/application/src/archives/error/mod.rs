use crate::port::compression::CompressionError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use sony_core_archive::file_path::FilePathError;
use sony_core_archive::header::HeaderError;
use sony_core_archive::manifest::ManifestError;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ArchiveError {
    Magic {
        magic: Vec<u8>,
    },
    HeaderLength {
        byte_count: usize,
    },
    Version {
        major_version: u16,
        minor_version: u16,
    },
    Packer {
        packer: [u8; 4],
    },
    RecordLength {
        record_length: usize,
    },
    Length {
        byte_count: usize,
    },
    Manifest {
        count: usize,
    },
    FilePath {
        letters: String,
    },
    Digest {
        letters: String,
    },
    FirstBlock {
        letters: String,
    },
    Block {
        index: usize,
    },
    BlockLength {
        index: usize,
        byte_count: usize,
        length: usize,
    },
    UnpackedLength {
        index: usize,
        byte_count: usize,
        length: usize,
    },
    Packing {
        byte_count: usize,
    },
}

impl Layer for ArchiveError {
    type Layer = ApplicationLayer;
}

impl From<sony_core_archive::ArchiveError> for ArchiveError {
    fn from(error: sony_core_archive::ArchiveError) -> Self {
        match error {
            sony_core_archive::ArchiveError::Length { byte_count } => Self::Length { byte_count },
            sony_core_archive::ArchiveError::Header { header } => Self::from(header),
            sony_core_archive::ArchiveError::Manifest { manifest } => Self::from(manifest),
            sony_core_archive::ArchiveError::Block { index } => Self::Block { index },
            sony_core_archive::ArchiveError::BlockLength {
                index,
                byte_count,
                length,
            } => Self::BlockLength {
                index,
                byte_count,
                length,
            },
            sony_core_archive::ArchiveError::Digest { letters } => Self::Digest { letters },
            sony_core_archive::ArchiveError::FirstBlock { letters } => Self::FirstBlock { letters },
        }
    }
}

impl From<HeaderError> for ArchiveError {
    fn from(error: HeaderError) -> Self {
        match error {
            HeaderError::Magic { magic } => Self::Magic { magic },
            HeaderError::Length { byte_count } => Self::HeaderLength { byte_count },
            HeaderError::Version {
                major_version,
                minor_version,
            } => Self::Version {
                major_version,
                minor_version,
            },
            HeaderError::Packer { packer } => Self::Packer { packer },
            HeaderError::RecordLength { record_length } => Self::RecordLength { record_length },
        }
    }
}

impl From<ManifestError> for ArchiveError {
    fn from(error: ManifestError) -> Self {
        match error {
            ManifestError::Manifest { count } => Self::Manifest { count },
            ManifestError::FilePath { file_path } => Self::from(file_path),
        }
    }
}

impl From<FilePathError> for ArchiveError {
    fn from(error: FilePathError) -> Self {
        let FilePathError::FilePath { letters } = error;
        Self::FilePath { letters }
    }
}

impl From<CompressionError> for ArchiveError {
    fn from(error: CompressionError) -> Self {
        let CompressionError::Packing { byte_count } = error;
        Self::Packing { byte_count }
    }
}

impl fmt::Display for ArchiveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Magic { magic } => {
                let text = String::from_utf8_lossy(magic);
                write!(
                    formatter,
                    "[SONY] an archive begins with PSAR and this one begins with {text}."
                )
            }
            Self::HeaderLength { byte_count } | Self::Length { byte_count } => {
                write!(
                    formatter,
                    "[SONY] this file is {byte_count} bytes and states it is longer."
                )
            }
            Self::Version {
                major_version,
                minor_version,
            } => {
                write!(
                    formatter,
                    "[SONY] this repository has read the archive versions 1.3 and 1.4 and this one states {major_version}.{minor_version}."
                )
            }
            Self::Packer { packer } => {
                let text = String::from_utf8_lossy(packer);
                write!(
                    formatter,
                    "[SONY] the archives this crate reads are packed with zlib and this one states {text}."
                )
            }
            Self::RecordLength { record_length } => {
                write!(
                    formatter,
                    "[SONY] a record of an archive is 30 bytes or more and this archive states {record_length}."
                )
            }
            Self::Manifest { count } => {
                write!(
                    formatter,
                    "[SONY] the manifest of this archive names {count} files and the records value otherwise."
                )
            }
            Self::FilePath { letters } => {
                write!(
                    formatter,
                    "[SONY] {letters} is no path from the root of an archive to a file."
                )
            }
            Self::Digest { letters } => {
                write!(
                    formatter,
                    "[SONY] the record of {letters} gives the digest of another name."
                )
            }
            Self::FirstBlock { letters } => {
                write!(
                    formatter,
                    "[SONY] the record of {letters} points at an offset where its first block does not begin."
                )
            }
            Self::Block { index } => {
                write!(
                    formatter,
                    "[SONY] this archive ends before its block {index}."
                )
            }
            Self::BlockLength {
                index,
                byte_count,
                length,
            } => {
                write!(
                    formatter,
                    "[SONY] the block {index} of this archive is {byte_count} bytes and its part of the file is {length}."
                )
            }
            Self::UnpackedLength {
                index,
                byte_count,
                length,
            } => {
                write!(
                    formatter,
                    "[SONY] the block {index} of this archive unpacks to {byte_count} bytes and its part of the file is {length}."
                )
            }
            Self::Packing { byte_count } => {
                let error = CompressionError::Packing {
                    byte_count: *byte_count,
                };
                fmt::Display::fmt(&error, formatter)
            }
        }
    }
}

impl error::Error for ArchiveError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_of_a_header_has_its_measured_value() {
        let version = HeaderError::Version {
            major_version: 1,
            minor_version: 9,
        };
        let packer = HeaderError::Packer { packer: *b"lzma" };
        let length = HeaderError::Length { byte_count: 12 };
        let magic = b"PSAF".to_vec();
        let record_length = HeaderError::RecordLength { record_length: 29 };
        let magic = HeaderError::Magic { magic };
        let headers = [magic, version, packer, record_length, length];

        let texts = headers.map(|header| {
            let error = sony_core_archive::ArchiveError::from(header);
            ArchiveError::from(error).to_string()
        });

        let expectations = [
            "[SONY] an archive begins with PSAR and this one begins with PSAF.",
            "[SONY] this repository has read the archive versions 1.3 and 1.4 and this one states 1.9.",
            "[SONY] the archives this crate reads are packed with zlib and this one states lzma.",
            "[SONY] a record of an archive is 30 bytes or more and this archive states 29.",
            "[SONY] this file is 12 bytes and states it is longer.",
        ];
        assert_eq!(texts, expectations);
    }

    #[test]
    fn every_error_of_an_archive_has_its_measured_value() {
        let letters = String::from("one.pak");
        let errors = [
            sony_core_archive::ArchiveError::Length { byte_count: 40 },
            sony_core_archive::ArchiveError::Block { index: 3 },
            sony_core_archive::ArchiveError::Digest {
                letters: letters.clone(),
            },
            sony_core_archive::ArchiveError::FirstBlock { letters },
        ];

        let texts = errors.map(|error| ArchiveError::from(error).to_string());

        let expectations = [
            "[SONY] this file is 40 bytes and states it is longer.",
            "[SONY] this archive ends before its block 3.",
            "[SONY] the record of one.pak gives the digest of another name.",
            "[SONY] the record of one.pak points at an offset where its first block does not begin.",
        ];
        assert_eq!(texts, expectations);
    }

    #[test]
    fn every_error_of_a_manifest_has_its_measured_value() {
        let letters = String::from("/one.pak");
        let file_path = FilePathError::FilePath { letters };
        let manifests = [
            ManifestError::Manifest { count: 9 },
            ManifestError::from(file_path),
        ];

        let texts = manifests.map(|manifest| {
            let error = sony_core_archive::ArchiveError::from(manifest);
            ArchiveError::from(error).to_string()
        });

        let expectations = [
            "[SONY] the manifest of this archive names 9 files and the records value otherwise.",
            "[SONY] /one.pak is no path from the root of an archive to a file.",
        ];
        assert_eq!(texts, expectations);
    }

    #[test]
    fn a_block_of_another_length_states_both_lengths() {
        let error = sony_core_archive::ArchiveError::BlockLength {
            index: 3,
            byte_count: 70,
            length: 40,
        };
        let errors = [
            ArchiveError::from(error),
            ArchiveError::UnpackedLength {
                index: 3,
                byte_count: 30,
                length: 40,
            },
        ];

        let texts = errors.map(|error| error.to_string());

        let expectations = [
            "[SONY] the block 3 of this archive is 70 bytes and its part of the file is 40.",
            "[SONY] the block 3 of this archive unpacks to 30 bytes and its part of the file is 40.",
        ];
        assert_eq!(texts, expectations);
    }

    #[test]
    fn a_block_that_does_not_unpack_states_its_length() {
        let error = CompressionError::Packing { byte_count: 6 };

        let text = ArchiveError::from(error).to_string();

        assert_eq!(text, "[SONY] 6 packed bytes did not unpack.");
    }
}
