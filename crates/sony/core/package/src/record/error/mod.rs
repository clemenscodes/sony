use crate::record::kind;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RecordError {
    Kind { kind: kind::KindError },
}

impl fmt::Display for RecordError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Kind { kind } => fmt::Display::fmt(kind, formatter),
        }
    }
}

impl error::Error for RecordError {}

impl From<kind::KindError> for RecordError {
    fn from(kind: kind::KindError) -> Self {
        Self::Kind { kind }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_this_repository_has_never_read_is_shown_as_the_kind_states_it() {
        let kind = bytes::Integer::from([0x00, 0x00, 0x00, 0x07]);
        let kind = kind::KindError::Kind { kind };

        let error = RecordError::from(kind);

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] this repository knows the kinds 1, 2, 3, 4 and 9 of a record and this one states 7."
        );
    }
}
