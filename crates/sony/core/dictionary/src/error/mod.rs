use domain_driven_design_application::layer::{DomainLayer, Layer};
use sony_core_identifier::Identifier;
use sony_core_name::Name;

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
}

impl Layer for DictionaryError {
    type Layer = DomainLayer;
}
