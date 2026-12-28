use domain_driven_design_application::layer::{DomainLayer, Layer};
use sony_core_blob::BlobError;
use sony_core_content_identifier::ContentIdentifierError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum HeaderError {
    Magic {
        magic: [u8; 4],
    },
    Length {
        byte_count: usize,
    },
    Version {
        version: u32,
    },
    License {
        license: u32,
    },
    Flags {
        flags: u32,
    },
    ContentIdentifier {
        content_identifier: ContentIdentifierError,
    },
}

impl Layer for HeaderError {
    type Layer = DomainLayer;
}

impl From<BlobError> for HeaderError {
    fn from(error: BlobError) -> Self {
        let BlobError::Length { byte_count } = error;
        Self::Length { byte_count }
    }
}

impl From<ContentIdentifierError> for HeaderError {
    fn from(content_identifier: ContentIdentifierError) -> Self {
        Self::ContentIdentifier { content_identifier }
    }
}
