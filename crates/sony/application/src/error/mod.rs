use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use sony_core_dictionary::DictionaryError;
use sony_core_identifier::IdentifierError;
use sony_core_name::NameError;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum CatalogError {
    Dictionary { error: DictionaryError },
    Identifier { error: IdentifierError },
    Name { error: NameError },
}

impl Layer for CatalogError {
    type Layer = ApplicationLayer;
}

impl From<DictionaryError> for CatalogError {
    fn from(error: DictionaryError) -> Self {
        Self::Dictionary { error }
    }
}

impl From<IdentifierError> for CatalogError {
    fn from(error: IdentifierError) -> Self {
        Self::Identifier { error }
    }
}

impl From<NameError> for CatalogError {
    fn from(error: NameError) -> Self {
        Self::Name { error }
    }
}

impl fmt::Display for CatalogError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Dictionary { error } => fmt::Display::fmt(error, formatter),
            Self::Identifier { error } => fmt::Display::fmt(error, formatter),
            Self::Name { error } => fmt::Display::fmt(error, formatter),
        }
    }
}

impl error::Error for CatalogError {}
