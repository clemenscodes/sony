use crate::catalog::CatalogError;
use crate::catalog::function::Function;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Derivation {
    name: String,
}

impl Layer for Derivation {
    type Layer = ApplicationLayer;
}

impl Query for Derivation {
    type Output = Result<Function, CatalogError>;
}

impl Derivation {
    pub(crate) fn name(&self) -> &str {
        &self.name
    }
}

impl From<String> for Derivation {
    fn from(name: String) -> Self {
        Self { name }
    }
}
