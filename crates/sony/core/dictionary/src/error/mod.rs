use sony_core_identifier::Identifier;
use sony_core_name::{Name, NameError};
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DictionaryError {
    Collision {
        identifier: Identifier,
        name: Name,
        entry_name: Name,
    },
    Absence {
        identifier: Identifier,
    },
    Vacancy,
    Name {
        name: NameError,
    },
}

impl fmt::Display for DictionaryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Collision {
                identifier,
                name,
                entry_name,
            } => {
                write!(
                    formatter,
                    "[SONY] {name} and {entry_name} both yield {identifier}, so the identifier no longer names one function."
                )
            }
            Self::Absence { identifier } => {
                write!(
                    formatter,
                    "[SONY] no name of this dictionary yields {identifier}."
                )
            }
            Self::Vacancy => {
                write!(
                    formatter,
                    "[SONY] a dictionary is made of at least one name."
                )
            }
            Self::Name { name } => fmt::Display::fmt(name, formatter),
        }
    }
}

impl error::Error for DictionaryError {}

impl From<NameError> for DictionaryError {
    fn from(name: NameError) -> Self {
        Self::Name { name }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_names_that_yield_one_identifier_are_both_named() {
        let identifier = Identifier::try_from("32FAAF58").unwrap();
        let name = Name::try_from("cellHttpUtilParseUri").unwrap();
        let entry_name = Name::try_from("somethingElse").unwrap();

        let error = DictionaryError::Collision {
            identifier,
            name,
            entry_name,
        };

        let error_text = error.to_string();
        assert!(error_text.contains("cellHttpUtilParseUri"));
        assert!(error_text.contains("somethingElse"));
        assert!(error_text.contains("32FAAF58"));
    }

    #[test]
    fn an_identifier_no_name_yields_is_shown() {
        let identifier = Identifier::try_from("DEADBEEF").unwrap();

        let error = DictionaryError::Absence { identifier };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] no name of this dictionary yields DEADBEEF."
        );
    }

    #[test]
    fn a_dictionary_of_no_names_states_what_a_dictionary_needs() {
        let error = DictionaryError::Vacancy;

        let error_text = error.to_string();

        assert_eq!(
            error_text,
            "[SONY] a dictionary is made of at least one name."
        );
    }

    #[test]
    fn an_error_of_a_name_reaches_the_dictionary_it_was_read_for() {
        let text = String::from("cell Http");
        let name = NameError::Name { text };

        let error = DictionaryError::from(name.clone());

        assert_eq!(error, DictionaryError::Name { name });
    }

    #[test]
    fn an_entry_that_is_no_name_is_shown_as_the_name_states_it() {
        let text = String::from("cell Http");
        let name = NameError::Name { text };

        let error = DictionaryError::Name { name };

        let error_text = error.to_string();
        assert_eq!(error_text, "[SONY] cell Http is no name.");
    }
}
