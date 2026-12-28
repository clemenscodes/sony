use crate::port::compression::CompressionError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use sony_core_blob::BlobError;
use sony_core_executable::header::HeaderError;
use sony_core_executable::license::LicenseError;
use sony_core_executable::metadata::MetadataError;
use sony_core_executable::segment::SegmentError;
use sony_core_executable::vault::VaultError;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ExecutableError {
    Magic { magic: Vec<u8> },
    HeaderLength { byte_count: usize },
    LicenseLength { byte_count: usize },
    License { license: u32 },
    Keyset { revision: u16, program: u32 },
    MetadataLength { byte_count: usize },
    Metadata,
    Length { byte_count: usize },
    Packing { byte_count: usize },
    Ceiling { length: usize },
}

impl Layer for ExecutableError {
    type Layer = ApplicationLayer;
}

impl From<HeaderError> for ExecutableError {
    fn from(error: HeaderError) -> Self {
        match error {
            HeaderError::Magic { magic } => Self::Magic { magic },
            HeaderError::Length { byte_count } => Self::HeaderLength { byte_count },
        }
    }
}

impl From<LicenseError> for ExecutableError {
    fn from(error: LicenseError) -> Self {
        match error {
            LicenseError::Length { byte_count } => Self::LicenseLength { byte_count },
            LicenseError::License { license } => Self::License { license },
        }
    }
}

impl From<VaultError> for ExecutableError {
    fn from(error: VaultError) -> Self {
        let VaultError::Keyset { revision, program } = error;
        Self::Keyset { revision, program }
    }
}

impl From<MetadataError> for ExecutableError {
    fn from(error: MetadataError) -> Self {
        match error {
            MetadataError::Length { byte_count } => Self::MetadataLength { byte_count },
            MetadataError::Metadata => Self::Metadata,
        }
    }
}

impl From<SegmentError> for ExecutableError {
    fn from(error: SegmentError) -> Self {
        match error {
            SegmentError::Length { byte_count } => Self::Length { byte_count },
            SegmentError::Metadata { metadata } => Self::from(metadata),
        }
    }
}

impl From<sony_core_executable::ExecutableError> for ExecutableError {
    fn from(error: sony_core_executable::ExecutableError) -> Self {
        let sony_core_executable::ExecutableError::Ceiling { length } = error;
        Self::Ceiling { length }
    }
}

impl From<BlobError> for ExecutableError {
    fn from(error: BlobError) -> Self {
        let BlobError::Length { byte_count } = error;
        Self::Length { byte_count }
    }
}

impl From<CompressionError> for ExecutableError {
    fn from(error: CompressionError) -> Self {
        let CompressionError::Packing { byte_count } = error;
        Self::Packing { byte_count }
    }
}

impl fmt::Display for ExecutableError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Magic { magic } => {
                let text = String::from_utf8_lossy(magic);
                write!(
                    formatter,
                    "[SONY] a signed executable begins with SCE and this one begins with {text}."
                )
            }
            Self::HeaderLength { byte_count }
            | Self::LicenseLength { byte_count }
            | Self::MetadataLength { byte_count }
            | Self::Length { byte_count } => {
                write!(
                    formatter,
                    "[SONY] this file is {byte_count} bytes and states it is longer."
                )
            }
            Self::License { license } => {
                write!(
                    formatter,
                    "[SONY] a license of {license} needs a key this repository does not have."
                )
            }
            Self::Keyset { revision, program } => {
                write!(
                    formatter,
                    "[SONY] no keyset here fits revision {revision} of program type {program}."
                )
            }
            Self::Metadata => {
                write!(
                    formatter,
                    "[SONY] the metadata did not decrypt, so the keyset is the wrong one."
                )
            }
            Self::Packing { byte_count } => {
                let error = CompressionError::Packing {
                    byte_count: *byte_count,
                };
                fmt::Display::fmt(&error, formatter)
            }
            Self::Ceiling { length } => {
                write!(
                    formatter,
                    "[SONY] an executable is 4294967295 bytes or fewer and this one states {length}."
                )
            }
        }
    }
}

impl error::Error for ExecutableError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_length_a_file_does_not_reach_reads_the_same() {
        let byte_count: usize = 4;
        let errors = [
            ExecutableError::from(HeaderError::Length { byte_count }),
            ExecutableError::from(LicenseError::Length { byte_count }),
            ExecutableError::from(MetadataError::Length { byte_count }),
            ExecutableError::from(SegmentError::Length { byte_count }),
            ExecutableError::from(BlobError::Length { byte_count }),
        ];

        let texts = errors.map(|error| error.to_string());

        let expectation = "[SONY] this file is 4 bytes and states it is longer.";
        assert_eq!(texts, [expectation; 5]);
    }

    #[test]
    fn every_error_of_a_decryption_has_its_measured_value() {
        let magic = b"\x7FELF".to_vec();
        let vault = VaultError::Keyset {
            revision: 25,
            program: 4,
        };
        let metadata = MetadataError::Metadata;
        let ceiling = sony_core_executable::ExecutableError::Ceiling { length: 4294967296 };
        let errors = [
            ExecutableError::from(HeaderError::Magic { magic }),
            ExecutableError::from(LicenseError::License { license: 2 }),
            ExecutableError::from(vault),
            ExecutableError::from(SegmentError::Metadata { metadata }),
            ExecutableError::from(CompressionError::Packing { byte_count: 6 }),
            ExecutableError::from(ceiling),
        ];

        let texts = errors.map(|error| error.to_string());

        let expectations = [
            "[SONY] a signed executable begins with SCE and this one begins with \x7FELF.",
            "[SONY] a license of 2 needs a key this repository does not have.",
            "[SONY] no keyset here fits revision 25 of program type 4.",
            "[SONY] the metadata did not decrypt, so the keyset is the wrong one.",
            "[SONY] 6 packed bytes did not unpack.",
            "[SONY] an executable is 4294967295 bytes or fewer and this one states 4294967296.",
        ];
        assert_eq!(texts, expectations);
    }
}
