use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Section {
    offset: usize,
    length: usize,
    kind: u32,
    program_index: usize,
    key: u32,
    key_index: usize,
    vector_index: usize,
    packing: u32,
}

impl Layer for Section {
    type Layer = DomainLayer;
}

impl ValueObject for Section {}

impl Section {
    pub(crate) const LENGTH: usize = 0x30;

    const PROGRAM: u32 = 2;
    const KEY: u32 = 3;
    const PACKING: u32 = 2;

    pub(crate) fn offset(&self) -> usize {
        self.offset
    }

    pub(crate) fn length(&self) -> usize {
        self.length
    }

    pub(crate) fn program_index(&self) -> usize {
        self.program_index
    }

    pub(crate) fn key_index(&self) -> usize {
        self.key_index
    }

    pub(crate) fn vector_index(&self) -> usize {
        self.vector_index
    }

    pub(crate) fn has_program(&self) -> bool {
        self.kind == Self::PROGRAM && self.key == Self::KEY
    }

    pub(crate) fn has_packing(&self) -> bool {
        self.packing == Self::PACKING
    }
}

impl From<Field<{ Section::LENGTH }>> for Section {
    fn from(field: Field<{ Section::LENGTH }>) -> Self {
        let section_bytes = field.bytes();
        let offset: Field<8> = Field::from(&section_bytes[0x00..0x08]);
        let offset = usize::from(offset);
        let length: Field<8> = Field::from(&section_bytes[0x08..0x10]);
        let length = usize::from(length);
        let kind: Field<4> = Field::from(&section_bytes[0x10..0x14]);
        let kind = u32::from(kind);
        let program_index: Field<4> = Field::from(&section_bytes[0x14..0x18]);
        let program_index = usize::from(program_index);
        let key: Field<4> = Field::from(&section_bytes[0x20..0x24]);
        let key = u32::from(key);
        let key_index: Field<4> = Field::from(&section_bytes[0x24..0x28]);
        let key_index = usize::from(key_index);
        let vector_index: Field<4> = Field::from(&section_bytes[0x28..0x2C]);
        let vector_index = usize::from(vector_index);
        let packing: Field<4> = Field::from(&section_bytes[0x2C..0x30]);
        let packing = u32::from(packing);
        Self {
            offset,
            length,
            kind,
            program_index,
            key,
            key_index,
            vector_index,
            packing,
        }
    }
}
