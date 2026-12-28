mod error;

pub use error::LicenseError;

use crate::licenses::klicensee::Klicensee;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Derivation {
    license: Vec<u8>,
}

impl Layer for Derivation {
    type Layer = ApplicationLayer;
}

impl Query for Derivation {
    type Output = Result<Klicensee, LicenseError>;
}

impl From<Vec<u8>> for Derivation {
    fn from(license: Vec<u8>) -> Self {
        Self { license }
    }
}

impl From<Derivation> for Vec<u8> {
    fn from(derivation: Derivation) -> Self {
        derivation.license
    }
}
