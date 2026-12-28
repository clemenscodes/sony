use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use sony_core_content_identifier::ContentIdentifierError;
use sony_core_package::ciphertext::CiphertextError;
use sony_core_package::file::path::FilePathError;
use sony_core_package::header::HeaderError;
use sony_core_package::metadata::MetadataError;
use sony_core_package::record::RecordError;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PackageError {
    Magic { magic: [u8; 4] },
    HeaderLength { byte_count: usize },
    Release { release: u16 },
    Platform { platform: u16 },
    ContentIdentifier { byte: u8 },
    Length { byte_count: usize },
    MetadataLength { byte_count: usize },
    Metadata { offset: usize, ceiling: usize },
    EntryLength { byte_count: usize },
    RecordKind { kind: u32 },
    Name { letters: usize },
    Contents { offset: usize, length: usize },
    Offset { offset: usize },
    FilePath { letters: String },
    Letters,
}

impl Layer for PackageError {
    type Layer = ApplicationLayer;
}

impl From<CiphertextError> for PackageError {
    fn from(error: CiphertextError) -> Self {
        match error {
            CiphertextError::Length { byte_count } => Self::Length { byte_count },
            CiphertextError::Header { header } => Self::from(header),
            CiphertextError::Metadata { metadata } => Self::from(metadata),
        }
    }
}

impl From<HeaderError> for PackageError {
    fn from(error: HeaderError) -> Self {
        match error {
            HeaderError::Magic { magic } => Self::Magic { magic },
            HeaderError::Length { byte_count } => Self::HeaderLength { byte_count },
            HeaderError::Release { release } => Self::Release { release },
            HeaderError::Platform { platform } => Self::Platform { platform },
            HeaderError::ContentIdentifier {
                content_identifier: ContentIdentifierError::Letter { byte },
            } => Self::ContentIdentifier { byte },
        }
    }
}

impl From<MetadataError> for PackageError {
    fn from(error: MetadataError) -> Self {
        match error {
            MetadataError::Length { byte_count } => Self::MetadataLength { byte_count },
            MetadataError::Metadata { offset, ceiling } => Self::Metadata { offset, ceiling },
            MetadataError::Entry { byte_count } => Self::EntryLength { byte_count },
        }
    }
}

impl From<sony_core_package::PackageError> for PackageError {
    fn from(error: sony_core_package::PackageError) -> Self {
        match error {
            sony_core_package::PackageError::Name { letters } => Self::Name { letters },
            sony_core_package::PackageError::Contents { offset, length } => {
                Self::Contents { offset, length }
            }
            sony_core_package::PackageError::Offset { offset } => Self::Offset { offset },
            sony_core_package::PackageError::FilePath { file_path } => Self::from(file_path),
            sony_core_package::PackageError::Record {
                record: RecordError::Kind { kind },
            } => Self::RecordKind { kind },
        }
    }
}

impl From<FilePathError> for PackageError {
    fn from(error: FilePathError) -> Self {
        match error {
            FilePathError::FilePath { letters } => Self::FilePath { letters },
            FilePathError::Letters => Self::Letters,
        }
    }
}

impl fmt::Display for PackageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Magic { magic } => {
                let digits = magic.map(|byte| format!("{byte:02X}")).concat();
                write!(
                    formatter,
                    "[SONY] a package begins with 7F504B47 and this one begins with {digits}."
                )
            }
            Self::HeaderLength { byte_count } | Self::Length { byte_count } => {
                write!(
                    formatter,
                    "[SONY] this file is {byte_count} bytes and states it is longer."
                )
            }
            Self::Release { release } => {
                write!(
                    formatter,
                    "[SONY] every package this repository reads came from the store and this one states {release}."
                )
            }
            Self::Platform { platform } => {
                write!(
                    formatter,
                    "[SONY] this repository reads the packages of one console and this one states {platform}."
                )
            }
            Self::ContentIdentifier { byte } => {
                write!(
                    formatter,
                    "[SONY] a content identifier is letters and zeroes, and the byte {byte:02X} is neither."
                )
            }
            Self::MetadataLength { byte_count } => {
                write!(
                    formatter,
                    "[SONY] this file is {byte_count} bytes and its metadata begins behind that."
                )
            }
            Self::Metadata { offset, ceiling } => {
                write!(
                    formatter,
                    "[SONY] the entries of the metadata reach to {offset} and the metadata ends at {ceiling}."
                )
            }
            Self::EntryLength { byte_count } => {
                write!(
                    formatter,
                    "[SONY] an entry of the metadata needs more than the {byte_count} bytes that follow it."
                )
            }
            Self::RecordKind { kind } => {
                write!(
                    formatter,
                    "[SONY] this repository knows the kinds 1, 2, 3, 4 and 9 of a record and this one states {kind}."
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
            Self::FilePath { letters } => {
                write!(
                    formatter,
                    "[SONY] a file path of a package is a way under its installation directory and this one is {letters}."
                )
            }
            Self::Letters => {
                write!(
                    formatter,
                    "[SONY] a name in a package is letters and these bytes are none."
                )
            }
        }
    }
}

impl error::Error for PackageError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_error_of_a_header_has_its_measured_value() {
        let content_identifier = ContentIdentifierError::Letter { byte: 7 };
        let magic = *b"PSAR";
        let headers = [
            HeaderError::Magic { magic },
            HeaderError::Length { byte_count: 4 },
            HeaderError::Release { release: 0 },
            HeaderError::Platform { platform: 2 },
            HeaderError::ContentIdentifier { content_identifier },
        ];

        let texts = headers.map(|header| {
            let error = CiphertextError::from(header);
            PackageError::from(error).to_string()
        });

        let expectations = [
            "[SONY] a package begins with 7F504B47 and this one begins with 50534152.",
            "[SONY] this file is 4 bytes and states it is longer.",
            "[SONY] every package this repository reads came from the store and this one states 0.",
            "[SONY] this repository reads the packages of one console and this one states 2.",
            "[SONY] a content identifier is letters and zeroes, and the byte 07 is neither.",
        ];
        assert_eq!(texts, expectations);
    }

    #[test]
    fn every_error_of_the_metadata_has_its_measured_value() {
        let metadata_error = MetadataError::Metadata {
            offset: 9,
            ceiling: 8,
        };
        let errors = [
            CiphertextError::Length { byte_count: 4 },
            CiphertextError::from(MetadataError::Length { byte_count: 5 }),
            CiphertextError::from(metadata_error),
            CiphertextError::from(MetadataError::Entry { byte_count: 6 }),
        ];

        let texts = errors.map(|error| PackageError::from(error).to_string());

        let expectations = [
            "[SONY] this file is 4 bytes and states it is longer.",
            "[SONY] this file is 5 bytes and its metadata begins behind that.",
            "[SONY] the entries of the metadata reach to 9 and the metadata ends at 8.",
            "[SONY] an entry of the metadata needs more than the 6 bytes that follow it.",
        ];
        assert_eq!(texts, expectations);
    }

    #[test]
    fn every_error_of_a_record_has_its_measured_value() {
        let letters = String::from("../one");
        let file_path = FilePathError::FilePath { letters };
        let contents = sony_core_package::PackageError::Contents {
            offset: 1,
            length: 2,
        };
        let errors = [
            sony_core_package::PackageError::Name { letters: 300 },
            contents,
            sony_core_package::PackageError::Offset { offset: 3 },
            sony_core_package::PackageError::from(file_path),
            sony_core_package::PackageError::from(FilePathError::Letters),
            sony_core_package::PackageError::from(RecordError::Kind { kind: 99 }),
        ];

        let texts = errors.map(|error| PackageError::from(error).to_string());

        let expectations = [
            "[SONY] a name in a package is 256 letters or fewer and this one is 300.",
            "[SONY] a record names 2 bytes from 1 and the contents end before that.",
            "[SONY] a record names its name and its file from 3, and those are never one offset.",
            "[SONY] a file path of a package is a way under its installation directory and this one is ../one.",
            "[SONY] a name in a package is letters and these bytes are none.",
            "[SONY] this repository knows the kinds 1, 2, 3, 4 and 9 of a record and this one states 99.",
        ];
        assert_eq!(texts, expectations);
    }
}
