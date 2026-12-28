use crate::executables::ExecutableError;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Decryption {
    executable: Vec<u8>,
}

impl Layer for Decryption {
    type Layer = ApplicationLayer;
}

impl Query for Decryption {
    type Output = Result<Vec<u8>, ExecutableError>;
}

impl From<Vec<u8>> for Decryption {
    fn from(executable: Vec<u8>) -> Self {
        Self { executable }
    }
}

impl From<Decryption> for Vec<u8> {
    fn from(decryption: Decryption) -> Self {
        decryption.executable
    }
}
