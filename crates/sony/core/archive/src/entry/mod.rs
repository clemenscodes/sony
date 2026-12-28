use crate::block::Block;
use crate::record::digest::Digest;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Entry {
    digest: Digest,
    length: usize,
    blocks: Vec<Block>,
}

impl Layer for Entry {
    type Layer = DomainLayer;
}

impl ValueObject for Entry {}

impl Entry {
    pub(crate) fn digest(&self) -> &Digest {
        &self.digest
    }

    pub(crate) fn length(&self) -> usize {
        self.length
    }

    pub(crate) fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    pub(crate) fn block_count(&self) -> usize {
        self.blocks.len()
    }
}

impl From<(Digest, usize, Vec<Block>)> for Entry {
    fn from((digest, length, blocks): (Digest, usize, Vec<Block>)) -> Self {
        Self {
            digest,
            length,
            blocks,
        }
    }
}
