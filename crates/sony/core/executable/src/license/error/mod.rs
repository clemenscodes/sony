use domain_driven_design_application::layer::{DomainLayer, Layer};
use sony_core_blob::BlobError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum LicenseError {
    Length { byte_count: usize },
    License { license: u32 },
}

impl Layer for LicenseError {
    type Layer = DomainLayer;
}

impl From<BlobError> for LicenseError {
    fn from(error: BlobError) -> Self {
        let BlobError::Length { byte_count } = error;
        Self::Length { byte_count }
    }
}
