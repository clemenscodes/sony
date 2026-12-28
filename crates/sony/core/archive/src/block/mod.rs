use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Block {
    bytes: Vec<u8>,
}

impl Layer for Block {
    type Layer = DomainLayer;
}

impl ValueObject for Block {}

impl Block {
    const STREAM: u8 = 0x78;

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub fn has_packing(&self) -> bool {
        self.bytes.first() == Some(&Self::STREAM)
    }

    pub(crate) fn length(&self) -> usize {
        self.bytes.len()
    }
}

impl From<Vec<u8>> for Block {
    fn from(bytes: Vec<u8>) -> Self {
        Self { bytes }
    }
}

impl From<(&[u8], Vec<u8>)> for Block {
    fn from((chunk, packing): (&[u8], Vec<u8>)) -> Self {
        let bytes = match packing.len() < chunk.len() {
            true => packing,
            false => chunk.to_vec(),
        };
        Self { bytes }
    }
}

impl From<Block> for Vec<u8> {
    fn from(block: Block) -> Self {
        block.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn a_packing_shorter_than_its_chunk_is_the_block() {
        let chunk = [7; 9];
        let packing = vec![0x78, 1, 2];

        let block = Block::from((chunk.as_slice(), packing.clone()));

        assert!(block.has_packing());
        assert_eq!(block.bytes(), &packing);
        assert_eq!(block.length(), 3);
    }

    #[test]
    fn a_chunk_its_packing_makes_no_shorter_is_the_block() {
        let chunk = [7; 3];
        let packing = vec![0x78, 1, 2];

        let block = Block::from((chunk.as_slice(), packing));

        assert!(!block.has_packing());
        assert_eq!(Vec::from(block), chunk);
    }
}
