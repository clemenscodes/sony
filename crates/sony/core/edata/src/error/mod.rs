use crate::header;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EdataError {
    Klicensee,
    Header { header: header::HeaderError },
}

impl fmt::Display for EdataError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Klicensee => {
                write!(
                    formatter,
                    "[SONY] the hash of this protected file is not the one this klicensee yields, so this klicensee does not open it."
                )
            }
            Self::Header { header } => fmt::Display::fmt(header, formatter),
        }
    }
}

impl error::Error for EdataError {}

impl From<header::HeaderError> for EdataError {
    fn from(header: header::HeaderError) -> Self {
        Self::Header { header }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_klicensee_that_does_not_open_a_protected_file_is_shown_as_that() {
        let error = EdataError::Klicensee;

        let error_text = error.to_string();

        assert_eq!(
            error_text,
            "[SONY] the hash of this protected file is not the one this klicensee yields, so this klicensee does not open it."
        );
    }

    #[test]
    fn a_file_that_is_no_protected_file_is_shown_as_the_header_states_it() {
        let bytes: usize = 4;
        let header = header::HeaderError::Length { bytes };

        let error = EdataError::from(header);

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] this file is 4 bytes and a protected file is 256 or more."
        );
    }
}
