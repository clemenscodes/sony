use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use sony_core_content_identifier::ContentIdentifierError;
use sony_core_edata::header::HeaderError;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum EdataError {
    Magic { magic: [u8; 4] },
    Length { byte_count: usize },
    Version { version: u32 },
    License { license: u32 },
    Flags { flags: u32 },
    ContentIdentifier { byte: u8 },
    Klicensee,
}

impl Layer for EdataError {
    type Layer = ApplicationLayer;
}

impl From<HeaderError> for EdataError {
    fn from(error: HeaderError) -> Self {
        match error {
            HeaderError::Magic { magic } => Self::Magic { magic },
            HeaderError::Length { byte_count } => Self::Length { byte_count },
            HeaderError::Version { version } => Self::Version { version },
            HeaderError::License { license } => Self::License { license },
            HeaderError::Flags { flags } => Self::Flags { flags },
            HeaderError::ContentIdentifier {
                content_identifier: ContentIdentifierError::Letter { byte },
            } => Self::ContentIdentifier { byte },
        }
    }
}

impl From<sony_core_edata::EdataError> for EdataError {
    fn from(error: sony_core_edata::EdataError) -> Self {
        let sony_core_edata::EdataError::Klicensee = error;
        Self::Klicensee
    }
}

impl fmt::Display for EdataError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Magic { magic } => {
                let digits = magic.map(|byte| format!("{byte:02X}")).concat();
                write!(
                    formatter,
                    "[SONY] a protected file begins with 4E504400 and this one begins with {digits}."
                )
            }
            Self::Length { byte_count } => {
                write!(
                    formatter,
                    "[SONY] this file is {byte_count} bytes and a protected file is 256 or more."
                )
            }
            Self::Version { version } => {
                write!(
                    formatter,
                    "[SONY] this repository has read the version 2 of a protected file and this one states {version}."
                )
            }
            Self::License { license } => {
                write!(
                    formatter,
                    "[SONY] this repository opens a protected file with a license file, which is the kind 2, and this one states {license}."
                )
            }
            Self::Flags { flags } => {
                write!(
                    formatter,
                    "[SONY] this repository has read the flags 12 of a protected file and this one states {flags}."
                )
            }
            Self::ContentIdentifier { byte } => {
                write!(
                    formatter,
                    "[SONY] a content identifier is letters and zeroes, and the byte {byte:02X} is neither."
                )
            }
            Self::Klicensee => {
                write!(
                    formatter,
                    "[SONY] the hash of this protected file is not the one this klicensee yields, so this klicensee does not open it."
                )
            }
        }
    }
}

impl error::Error for EdataError {}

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
            HeaderError::Version { version: 3 },
            HeaderError::License { license: 1 },
            HeaderError::Flags { flags: 9 },
            HeaderError::ContentIdentifier { content_identifier },
        ];

        let texts = headers.map(|header| EdataError::from(header).to_string());

        let expectations = [
            "[SONY] a protected file begins with 4E504400 and this one begins with 50534152.",
            "[SONY] this file is 4 bytes and a protected file is 256 or more.",
            "[SONY] this repository has read the version 2 of a protected file and this one states 3.",
            "[SONY] this repository opens a protected file with a license file, which is the kind 2, and this one states 1.",
            "[SONY] this repository has read the flags 12 of a protected file and this one states 9.",
            "[SONY] a content identifier is letters and zeroes, and the byte 07 is neither.",
        ];
        assert_eq!(texts, expectations);
    }

    #[test]
    fn a_klicensee_that_does_not_open_a_file_is_an_error() {
        let error = sony_core_edata::EdataError::Klicensee;

        let text = EdataError::from(error).to_string();

        let expectation = "[SONY] the hash of this protected file is not the one this klicensee yields, so this klicensee does not open it.";
        assert_eq!(text, expectation);
    }
}
