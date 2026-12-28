#![no_std]

extern crate alloc;

mod error;

pub use error::BlobError;

use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct Blob {
    bytes: Vec<u8>,
}

impl Layer for Blob {
    type Layer = DomainLayer;
}

impl ValueObject for Blob {}

impl Blob {
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn length(&self) -> usize {
        self.bytes.len()
    }

    pub fn try_read_chunk(&self, offset: usize, length: usize) -> Result<&[u8], BlobError> {
        let chunk_end = offset.saturating_add(length);
        let chunk = self.bytes.get(offset..chunk_end);
        let byte_count = self.bytes.len();
        chunk.ok_or(BlobError::Length { byte_count })
    }

    pub fn try_read_field<const LENGTH: usize>(
        &self,
        offset: usize,
    ) -> Result<Field<LENGTH>, BlobError> {
        self.try_read_chunk(offset, LENGTH).map(Field::from)
    }

    pub fn write_chunk(self, offset: usize, chunk: &[u8]) -> Self {
        let mut bytes = self.bytes;
        let chunk_end = offset + chunk.len();
        if bytes.len() < chunk_end {
            bytes.resize(chunk_end, 0);
        }
        bytes[offset..chunk_end].copy_from_slice(chunk);
        Self { bytes }
    }
}

impl From<Vec<u8>> for Blob {
    fn from(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }
}

impl From<&[u8]> for Blob {
    fn from(chunk: &[u8]) -> Self {
        let bytes = chunk.to_vec();
        Self { bytes }
    }
}

impl From<Blob> for Vec<u8> {
    fn from(blob: Blob) -> Self {
        blob.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn a_chunk_is_the_bytes_from_its_offset() {
        let blob = Blob::from(vec![1, 2, 3, 4]);

        let chunk = blob.try_read_chunk(1, 2).unwrap();

        assert_eq!(chunk, &[2, 3]);
    }

    #[test]
    fn a_chunk_that_reaches_past_the_end_is_an_error() {
        let blob = Blob::from(vec![1, 2, 3, 4]);

        let chunk = blob.try_read_chunk(3, usize::MAX);

        let byte_count: usize = 4;
        assert_eq!(chunk.unwrap_err(), BlobError::Length { byte_count });
    }

    #[test]
    fn a_field_is_read_from_its_offset() {
        let blob = Blob::from([0, 0, 1, 2].as_slice());

        let field = blob.try_read_field::<2>(2).unwrap();

        assert_eq!(usize::from(field), 0x0102);
    }

    #[test]
    fn a_chunk_replaces_the_bytes_at_its_offset() {
        let blob = Blob::from(vec![1, 2, 3, 4]);

        let blob = blob.write_chunk(1, &[7, 8]);

        assert_eq!(blob.bytes(), &[1, 7, 8, 4]);
    }

    #[test]
    fn a_chunk_past_the_end_grows_the_blob() {
        let blob = Blob::from(vec![1]);

        let blob = blob.write_chunk(3, &[7]);

        assert_eq!(blob.length(), 4);
        assert_eq!(Vec::from(blob), vec![1, 0, 0, 7]);
    }
}
