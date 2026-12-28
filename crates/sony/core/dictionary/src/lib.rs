#![no_std]

extern crate alloc;

mod error;

pub mod entry;
pub mod names;

pub use error::DictionaryError;

use crate::entry::Entry;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_identifier::Identifier;
use sony_core_name::Name;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Dictionary {
    entries: BTreeMap<Identifier, Name>,
}

impl Layer for Dictionary {
    type Layer = DomainLayer;
}

impl ValueObject for Dictionary {}

impl Dictionary {
    pub fn try_resolve_name(&self, identifier: &Identifier) -> Result<&Name, DictionaryError> {
        let name = self.entries.get(identifier);
        let identifier = *identifier;
        name.ok_or(DictionaryError::Absence { identifier })
    }
}

impl TryFrom<Vec<Entry>> for Dictionary {
    type Error = DictionaryError;

    fn try_from(dictionary_entries: Vec<Entry>) -> Result<Self, Self::Error> {
        let mut entries: BTreeMap<Identifier, Name> = BTreeMap::new();
        for entry in dictionary_entries {
            let identifier = entry.identifier();
            let entry_name = entry.name().clone();
            let Some(name) = entries.insert(identifier, entry_name.clone()) else {
                continue;
            };
            if name != entry_name {
                return Err(DictionaryError::Collision {
                    identifier,
                    name,
                    entry_name,
                });
            }
        }
        if entries.is_empty() {
            return Err(DictionaryError::Vacancy);
        }
        Ok(Self { entries })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn an_identifier_resolves_to_the_name_of_its_entry() {
        let name = Name::try_from("sendto").unwrap();
        let identifier = Identifier::try_from("9647570B").unwrap();
        let entry = Entry::from((name.clone(), identifier));
        let dictionary = Dictionary::try_from(vec![entry.clone(), entry]).unwrap();

        let entry_name = dictionary.try_resolve_name(&identifier);

        assert_eq!(entry_name, Ok(&name));
    }

    #[test]
    fn an_identifier_without_an_entry_is_an_error() {
        let name = Name::try_from("sendto").unwrap();
        let identifier = Identifier::try_from("9647570B").unwrap();
        let entry = Entry::from((name, identifier));
        let dictionary = Dictionary::try_from(vec![entry]).unwrap();
        let identifier = Identifier::try_from("DEADBEEF").unwrap();

        let entry_name = dictionary.try_resolve_name(&identifier);

        let error = DictionaryError::Absence { identifier };
        assert_eq!(entry_name.unwrap_err(), error);
    }

    #[test]
    fn two_names_with_the_same_identifier_are_an_error() {
        let name = Name::try_from("sendto").unwrap();
        let entry_name = Name::try_from("recvfrom").unwrap();
        let identifier = Identifier::try_from("9647570B").unwrap();
        let entry = Entry::from((name.clone(), identifier));
        let entry_candidate = Entry::from((entry_name.clone(), identifier));

        let dictionary = Dictionary::try_from(vec![entry, entry_candidate]);

        let error = DictionaryError::Collision {
            identifier,
            name,
            entry_name,
        };
        assert_eq!(dictionary.unwrap_err(), error);
    }

    #[test]
    fn a_dictionary_without_an_entry_is_an_error() {
        let dictionary = Dictionary::try_from(Vec::new());

        assert_eq!(dictionary.unwrap_err(), DictionaryError::Vacancy);
    }
}
