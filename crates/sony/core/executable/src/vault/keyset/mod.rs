use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Keyset {
    revision: u16,
    program: u32,
    key: [u8; Keyset::KEY],
    vector: [u8; Keyset::VECTOR],
}

impl Layer for Keyset {
    type Layer = DomainLayer;
}

impl ValueObject for Keyset {}

impl Keyset {
    const KEY: usize = 32;
    const VECTOR: usize = 16;

    pub fn key(&self) -> &[u8; Self::KEY] {
        &self.key
    }

    pub fn vector(&self) -> &[u8; Self::VECTOR] {
        &self.vector
    }

    pub(crate) fn revision(&self) -> u16 {
        self.revision
    }

    pub(crate) fn program(&self) -> u32 {
        self.program
    }
}

impl From<(u16, u32, [u8; Keyset::KEY], [u8; Keyset::VECTOR])> for Keyset {
    fn from(
        (revision, program, key, vector): (u16, u32, [u8; Keyset::KEY], [u8; Keyset::VECTOR]),
    ) -> Self {
        Self {
            revision,
            program,
            key,
            vector,
        }
    }
}
