use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum EntryError {
    Length { bytes: usize },
}

impl fmt::Display for EntryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length { bytes } => {
                write!(
                    formatter,
                    "[SONY] an entry of the metadata needs more than the {bytes} bytes that follow it."
                )
            }
        }
    }
}

impl error::Error for EntryError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_that_reaches_past_the_metadata_is_shown_as_the_bytes_that_follow_it() {
        let bytes: usize = 4;

        let error = EntryError::Length { bytes };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] an entry of the metadata needs more than the 4 bytes that follow it."
        );
    }
}
