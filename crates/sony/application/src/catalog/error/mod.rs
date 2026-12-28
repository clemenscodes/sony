use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use sony_core_dictionary::DictionaryError;
use sony_core_identifier::IdentifierError;
use sony_core_name::NameError;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CatalogError {
    Collision {
        identifier: String,
        name: String,
        entry_name: String,
    },
    Absence {
        identifier: String,
    },
    Vacancy,
    Identifier {
        text: String,
    },
    Name {
        text: String,
    },
}

impl Layer for CatalogError {
    type Layer = ApplicationLayer;
}

impl From<DictionaryError> for CatalogError {
    fn from(error: DictionaryError) -> Self {
        match error {
            DictionaryError::Collision {
                identifier,
                name,
                entry_name,
            } => Self::Collision {
                identifier: identifier.to_string(),
                name: name.to_string(),
                entry_name: entry_name.to_string(),
            },
            DictionaryError::Absence { identifier } => Self::Absence {
                identifier: identifier.to_string(),
            },
            DictionaryError::Vacancy => Self::Vacancy,
        }
    }
}

impl From<IdentifierError> for CatalogError {
    fn from(error: IdentifierError) -> Self {
        let IdentifierError::Identifier { text } = error;
        Self::Identifier { text }
    }
}

impl From<NameError> for CatalogError {
    fn from(error: NameError) -> Self {
        let NameError::Name { text } = error;
        Self::Name { text }
    }
}

impl fmt::Display for CatalogError {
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
            Self::Identifier { text } => write!(formatter, "[SONY] {text} is no identifier."),
            Self::Name { text } => write!(formatter, "[SONY] {text} is no name."),
        }
    }
}

impl error::Error for CatalogError {}

#[cfg(test)]
mod tests {
    use super::*;
    use sony_core_identifier::Identifier;
    use sony_core_name::Name;

    #[test]
    fn every_error_of_a_dictionary_has_its_names() {
        let identifier = Identifier::try_from("9647570B").unwrap();
        let collision = DictionaryError::Collision {
            identifier,
            name: Name::try_from("sendto").unwrap(),
            entry_name: Name::try_from("recvfrom").unwrap(),
        };
        let absence = DictionaryError::Absence { identifier };
        let errors = [collision, absence, DictionaryError::Vacancy];

        let texts = errors.map(|error| CatalogError::from(error).to_string());

        let expectations = [
            "[SONY] sendto and recvfrom both yield 9647570B, so the identifier no longer names one function.",
            "[SONY] no name of this dictionary yields 9647570B.",
            "[SONY] a dictionary is made of at least one name.",
        ];
        assert_eq!(texts, expectations);
    }

    #[test]
    fn a_text_that_is_no_name_and_no_identifier_is_shown_as_it_is() {
        let text = String::from("cell Http");
        let name_error = NameError::Name { text: text.clone() };
        let identifier_error = IdentifierError::Identifier { text };

        let texts = [
            CatalogError::from(name_error).to_string(),
            CatalogError::from(identifier_error).to_string(),
        ];

        let expectations = [
            "[SONY] cell Http is no name.",
            "[SONY] cell Http is no identifier.",
        ];
        assert_eq!(texts, expectations);
    }
}
