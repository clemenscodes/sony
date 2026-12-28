use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) struct Program {
    field: Field<{ Program::LENGTH }>,
}

impl Layer for Program {
    type Layer = DomainLayer;
}

impl ValueObject for Program {}

impl Program {
    pub(crate) const LENGTH: usize = 0x38;

    pub(crate) fn bytes(&self) -> &[u8; Self::LENGTH] {
        self.field.bytes()
    }

    pub(crate) fn offset(&self) -> usize {
        let offset: Field<8> = Field::from(&self.bytes()[0x08..0x10]);
        usize::from(offset)
    }

    pub(crate) fn length(&self) -> usize {
        let length: Field<8> = Field::from(&self.bytes()[0x20..0x28]);
        usize::from(length)
    }
}

impl From<Field<{ Program::LENGTH }>> for Program {
    fn from(field: Field<{ Program::LENGTH }>) -> Self {
        Self { field }
    }
}
