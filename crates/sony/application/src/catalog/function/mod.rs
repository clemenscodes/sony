use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use sony_core_identifier::Identifier;
use sony_core_name::Name;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Function {
    name: String,
    identifier: String,
}

impl Layer for Function {
    type Layer = ApplicationLayer;
}

impl Function {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn identifier(&self) -> &str {
        &self.identifier
    }
}

impl From<(&Name, &Identifier)> for Function {
    fn from((function_name, function_identifier): (&Name, &Identifier)) -> Self {
        let name = function_name.to_string();
        let identifier = function_identifier.to_string();
        Self { name, identifier }
    }
}
