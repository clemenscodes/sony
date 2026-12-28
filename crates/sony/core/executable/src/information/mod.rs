use crate::header::Header;
use crate::metadata::MetadataError;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_blob::Blob;
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Information {
    key: [u8; Information::BLOCK],
    vector: [u8; Information::BLOCK],
}

impl Layer for Information {
    type Layer = DomainLayer;
}

impl ValueObject for Information {}

impl Information {
    pub const BLOCK: usize = 16;
    pub const BLOCKS: usize = 4;

    pub(crate) const LENGTH: usize = Self::BLOCK * Self::BLOCKS;

    pub fn key(&self) -> &[u8; Self::BLOCK] {
        &self.key
    }

    pub fn vector(&self) -> &[u8; Self::BLOCK] {
        &self.vector
    }

    pub fn try_read_ciphertext(
        signed_blob: &Blob,
        header: &Header,
    ) -> Result<[[u8; Self::BLOCK]; Self::BLOCKS], MetadataError> {
        let offset = header.metadata_offset() + Header::LENGTH;
        let chunk = signed_blob.try_read_chunk(offset, Self::LENGTH)?;
        let mut blocks = [[0; Self::BLOCK]; Self::BLOCKS];
        blocks.as_flattened_mut().copy_from_slice(chunk);
        Ok(blocks)
    }
}

impl TryFrom<[[u8; Information::BLOCK]; Information::BLOCKS]> for Information {
    type Error = MetadataError;

    fn try_from(
        blocks: [[u8; Information::BLOCK]; Information::BLOCKS],
    ) -> Result<Self, Self::Error> {
        let [key, key_padding, vector, vector_padding] = blocks;
        let padding = [0; Self::BLOCK];
        if key_padding != padding || vector_padding != padding {
            return Err(MetadataError::Metadata);
        }
        Ok(Self { key, vector })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elf::tests::fixture::signed_blob_factory;

    #[test]
    fn the_ciphertext_is_the_blocks_that_follow_the_header_of_the_metadata() {
        let signed_blob = signed_blob_factory()
            .write_chunk(0x120, &[1; 0x10])
            .write_chunk(0x150, &[4; 0x10]);
        let header = Header::try_from(&signed_blob).unwrap();

        let blocks = Information::try_read_ciphertext(&signed_blob, &header).unwrap();

        assert_eq!(blocks, [[1; 0x10], [0; 0x10], [0; 0x10], [4; 0x10]]);
    }

    #[test]
    fn a_ciphertext_past_the_end_of_the_file_is_an_error() {
        let signed_blob = signed_blob_factory().write_chunk(0x0E, &[3, 0xF0]);
        let header = Header::try_from(&signed_blob).unwrap();

        let blocks = Information::try_read_ciphertext(&signed_blob, &header);

        let byte_count: usize = 0x400;
        assert_eq!(blocks.unwrap_err(), MetadataError::Length { byte_count });
    }

    #[test]
    fn information_has_a_key_and_a_vector() {
        let blocks = [[1; 0x10], [0; 0x10], [3; 0x10], [0; 0x10]];

        let information = Information::try_from(blocks).unwrap();

        assert_eq!(information.key(), &[1; 0x10]);
        assert_eq!(information.vector(), &[3; 0x10]);
    }

    #[test]
    fn a_padding_that_is_not_zero_is_an_error() {
        let blocks = [[1; 0x10], [0; 0x10], [3; 0x10], [4; 0x10]];

        let information = Information::try_from(blocks);

        assert_eq!(information.unwrap_err(), MetadataError::Metadata);
    }
}
