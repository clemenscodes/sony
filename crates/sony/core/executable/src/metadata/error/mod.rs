use domain_driven_design_application::layer::{DomainLayer, Layer};
use sony_core_blob::BlobError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum MetadataError {
    Length { byte_count: usize },
    Metadata,
}

impl Layer for MetadataError {
    type Layer = DomainLayer;
}

impl From<BlobError> for MetadataError {
    fn from(error: BlobError) -> Self {
        let BlobError::Length { byte_count } = error;
        Self::Length { byte_count }
    }
}
