use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_identifier::Identifier;
use sony_core_name::Name;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Entry {
    name: Name,
    identifier: Identifier,
}

impl Layer for Entry {
    type Layer = DomainLayer;
}

impl ValueObject for Entry {}

impl Entry {
    pub(crate) fn name(&self) -> &Name {
        &self.name
    }

    pub(crate) fn identifier(&self) -> Identifier {
        self.identifier
    }
}

impl From<(Name, Identifier)> for Entry {
    fn from((name, identifier): (Name, Identifier)) -> Self {
        Self { name, identifier }
    }
}
