use crate::file::path;
use crate::header;
use crate::metadata;
use crate::record;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PackageError {
    Length { bytes: usize },
    Name { letters: usize },
    Contents { offset: usize, length: usize },
    Offset { offset: usize },
    Header { header: header::HeaderError },
    Metadata { metadata: metadata::MetadataError },
    Record { record: record::RecordError },
    FilePath { file_path: path::FilePathError },
}

impl fmt::Display for PackageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length { bytes } => {
                write!(
                    formatter,
                    "[SONY] this file is {bytes} bytes and states it is longer."
                )
            }
            Self::Name { letters } => {
                write!(
                    formatter,
                    "[SONY] a name in a package is 256 letters or fewer and this one is {letters}."
                )
            }
            Self::Contents { offset, length } => {
                write!(
                    formatter,
                    "[SONY] a record names {length} bytes from {offset} and the contents end before that."
                )
            }
            Self::Offset { offset } => {
                write!(
                    formatter,
                    "[SONY] a record names its name and its file from {offset}, and those are never one offset."
                )
            }
            Self::Header { header } => fmt::Display::fmt(header, formatter),
            Self::Metadata { metadata } => fmt::Display::fmt(metadata, formatter),
            Self::Record { record } => fmt::Display::fmt(record, formatter),
            Self::FilePath { file_path } => fmt::Display::fmt(file_path, formatter),
        }
    }
}

impl error::Error for PackageError {}

impl From<path::FilePathError> for PackageError {
    fn from(file_path: path::FilePathError) -> Self {
        Self::FilePath { file_path }
    }
}

impl From<header::HeaderError> for PackageError {
    fn from(header: header::HeaderError) -> Self {
        Self::Header { header }
    }
}

impl From<metadata::MetadataError> for PackageError {
    fn from(metadata: metadata::MetadataError) -> Self {
        Self::Metadata { metadata }
    }
}

impl From<record::RecordError> for PackageError {
    fn from(record: record::RecordError) -> Self {
        Self::Record { record }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_that_reach_past_the_metadata_are_shown_as_the_metadata_states_them() {
        let offset: usize = 200;
        let ceiling: usize = 128;
        let metadata = metadata::MetadataError::Metadata { offset, ceiling };

        let error = PackageError::Metadata { metadata };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] the entries of the metadata reach to 200 and the metadata ends at 128."
        );
    }

    #[test]
    fn an_error_of_the_metadata_reaches_the_package_it_was_read_for() {
        let offset: usize = 200;
        let ceiling: usize = 128;
        let metadata = metadata::MetadataError::Metadata { offset, ceiling };

        let error = PackageError::from(metadata.clone());

        assert_eq!(error, PackageError::Metadata { metadata });
    }

    #[test]
    fn a_file_that_ends_before_its_contents_do_is_shown_as_the_bytes_it_has() {
        let bytes: usize = 4;

        let error = PackageError::Length { bytes };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] this file is 4 bytes and states it is longer."
        );
    }

    #[test]
    fn a_name_longer_than_a_package_allows_is_shown_as_the_letters_it_counts() {
        let letters: usize = 300;

        let error = PackageError::Name { letters };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] a name in a package is 256 letters or fewer and this one is 300."
        );
    }

    #[test]
    fn a_record_that_reaches_past_the_contents_is_shown_with_both_counts() {
        let offset: usize = 1000;
        let length: usize = 40;

        let error = PackageError::Contents { offset, length };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] a record names 40 bytes from 1000 and the contents end before that."
        );
    }

    #[test]
    fn a_record_whose_name_and_file_begin_alike_is_shown_with_that_one_offset() {
        let offset: usize = 64;

        let error = PackageError::Offset { offset };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] a record names its name and its file from 64, and those are never one offset."
        );
    }

    #[test]
    fn a_file_that_ends_before_a_header_is_shown_as_the_header_states_it() {
        let bytes: usize = 4;
        let header = header::HeaderError::Length { bytes };

        let error = PackageError::from(header);

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] this file is 4 bytes and states it is longer."
        );
    }

    #[test]
    fn bytes_that_are_no_record_are_shown_as_the_record_states_them() {
        let kind = bytes::Integer::from([0x00, 0x00, 0x00, 0x07]);
        let kind = record::kind::KindError::Kind { kind };
        let record = record::RecordError::Kind { kind };

        let error = PackageError::from(record);

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] this repository knows the kinds 1, 2, 3, 4 and 9 of a record and this one states 7."
        );
    }

    #[test]
    fn a_name_that_is_no_file_path_is_shown_as_the_file_path_states_it() {
        let file_path = path::FilePathError::Letters;

        let error = PackageError::from(file_path);

        let error_text = error.to_string();
        let file_path = path::FilePathError::Letters;
        assert_eq!(error_text, file_path.to_string());
    }
}
