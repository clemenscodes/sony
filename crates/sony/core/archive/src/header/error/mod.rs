use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use sony_core_blob::BlobError;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HeaderError {
    Magic {
        magic: Vec<u8>,
    },
    Length {
        byte_count: usize,
    },
    Version {
        major_version: u16,
        minor_version: u16,
    },
    RecordLength {
        record_length: usize,
    },
    Packer {
        packer: [u8; 4],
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
