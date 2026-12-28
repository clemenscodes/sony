use crate::header::HeaderError;
use crate::metadata::MetadataError;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use sony_core_blob::BlobError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum CiphertextError {
    Length { byte_count: usize },
    Header { header: HeaderError },
    Metadata { metadata: MetadataError },
}

impl Layer for CiphertextError {
    type Layer = DomainLayer;
}

impl From<BlobError> for CiphertextError {
    fn from(error: BlobError) -> Self {
        let BlobError::Length { byte_count } = error;
        Self::Length { byte_count }
    }
}

impl From<HeaderError> for CiphertextError {
    fn from(header: HeaderError) -> Self {
        Self::Header { header }
    }
}

impl From<MetadataError> for CiphertextError {
    fn from(metadata: MetadataError) -> Self {
        Self::Metadata { metadata }
    }
}
