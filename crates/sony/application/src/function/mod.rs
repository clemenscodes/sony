use domain_driven_design_core::layer::{ApplicationLayer, Layer};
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

impl From<&Name> for Function {
    fn from(function_name: &Name) -> Self {
        let name = function_name.to_string();
        let identifier = Identifier::from(function_name).to_string();
        Self { name, identifier }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_function_of_a_name_has_the_identifier_the_name_yields() {
        let name = Name::try_from("sendto").unwrap();

        let function = Function::from(&name);

        assert_eq!(function.name(), "sendto");
        assert_eq!(function.identifier(), "9647570B");
    }
}
