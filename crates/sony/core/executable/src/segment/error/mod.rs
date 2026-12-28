use crate::metadata::MetadataError;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use sony_core_blob::BlobError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum SegmentError {
    Length { byte_count: usize },
    Metadata { metadata: MetadataError },
}

impl Layer for SegmentError {
    type Layer = DomainLayer;
}

impl From<BlobError> for SegmentError {
    fn from(error: BlobError) -> Self {
        let BlobError::Length { byte_count } = error;
        Self::Length { byte_count }
    }
}

impl From<MetadataError> for SegmentError {
    fn from(metadata: MetadataError) -> Self {
        Self::Metadata { metadata }
    }
}
