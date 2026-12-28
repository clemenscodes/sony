use crate::header::HeaderError;
use crate::manifest::ManifestError;
use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use sony_core_blob::BlobError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ArchiveError {
    Length {
        byte_count: usize,
    },
    Header {
        header: HeaderError,
    },
    Manifest {
        manifest: ManifestError,
    },
    Block {
        index: usize,
    },
    BlockLength {
        index: usize,
        byte_count: usize,
        length: usize,
    },
    Digest {
        letters: String,
    },
    FirstBlock {
        letters: String,
    },
}

impl Layer for ArchiveError {
    type Layer = DomainLayer;
}

impl From<BlobError> for ArchiveError {
    fn from(error: BlobError) -> Self {
        let BlobError::Length { byte_count } = error;
        Self::Length { byte_count }
    }
}

impl From<HeaderError> for ArchiveError {
    fn from(header: HeaderError) -> Self {
        Self::Header { header }
    }
}

impl From<ManifestError> for ArchiveError {
    fn from(manifest: ManifestError) -> Self {
        Self::Manifest { manifest }
    }
}
