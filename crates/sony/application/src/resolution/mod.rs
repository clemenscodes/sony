use crate::error::CatalogError;
use crate::function::Function;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Resolution {
    identifier: String,
}

impl Layer for Resolution {
    type Layer = ApplicationLayer;
}

impl Query for Resolution {
    type Output = Result<Function, CatalogError>;
}

impl Resolution {
    pub(crate) fn identifier(&self) -> &str {
        &self.identifier
    }
}

impl From<String> for Resolution {
    fn from(identifier: String) -> Self {
        Self { identifier }
    }
}
