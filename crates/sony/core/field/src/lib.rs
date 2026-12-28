#![no_std]

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Field<const LENGTH: usize> {
    bytes: [u8; LENGTH],
}

impl<const LENGTH: usize> Layer for Field<LENGTH> {
    type Layer = DomainLayer;
}

impl<const LENGTH: usize> ValueObject for Field<LENGTH> {}

impl<const LENGTH: usize> Field<LENGTH> {
    pub fn bytes(&self) -> &[u8; LENGTH] {
        &self.bytes
    }
}

impl<const LENGTH: usize> From<&[u8]> for Field<LENGTH> {
    fn from(chunk: &[u8]) -> Self {
        let mut bytes = [0; LENGTH];
        for (byte, value) in bytes.iter_mut().rev().zip(chunk.iter().rev()) {
            *byte = *value;
        }
        Self { bytes }
    }
}

impl<const LENGTH: usize> From<usize> for Field<LENGTH> {
    fn from(value: usize) -> Self {
        let value_bytes = value.to_be_bytes();
        Self::from(value_bytes.as_slice())
    }
}

impl<const LENGTH: usize> From<Field<LENGTH>> for usize {
    fn from(field: Field<LENGTH>) -> Self {
        let mut value = 0;
        for byte in field.bytes {
            value = value << 8 | Self::from(byte);
        }
        value
    }
}

impl From<Field<2>> for u16 {
    fn from(field: Field<2>) -> Self {
        Self::from_be_bytes(field.bytes)
    }
}

impl From<Field<4>> for u32 {
    fn from(field: Field<4>) -> Self {
        Self::from_be_bytes(field.bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_field_has_the_bytes_of_its_chunk() {
        let chunk = [0x7F, 0x50, 0x4B, 0x47];

        let field: Field<4> = Field::from(chunk.as_slice());

        assert_eq!(field.bytes(), &chunk);
    }

    #[test]
    fn a_chunk_shorter_than_its_field_has_zeroes_in_front() {
        let chunk = [0x01, 0x02];

        let field: Field<4> = Field::from(chunk.as_slice());

        assert_eq!(field.bytes(), &[0, 0, 0x01, 0x02]);
    }

    #[test]
    fn a_field_is_a_value_with_its_highest_byte_in_front() {
        let field: Field<5> = Field::from([0, 0, 0x01, 0x02, 0x03].as_slice());

        let value = usize::from(field);

        assert_eq!(value, 0x010203);
    }

    #[test]
    fn a_value_goes_into_a_field_and_comes_back_the_same() {
        let value: usize = 0x0102030405;

        let field: Field<5> = Field::from(value);

        assert_eq!(field.bytes(), &[1, 2, 3, 4, 5]);
        assert_eq!(usize::from(field), value);
    }

    #[test]
    fn a_field_of_two_bytes_is_a_value_of_two_bytes() {
        let field: Field<2> = Field::from([0x80, 0x01].as_slice());

        let value = u16::from(field);

        assert_eq!(value, 0x8001);
    }

    #[test]
    fn a_field_of_four_bytes_is_a_value_of_four_bytes() {
        let field: Field<4> = Field::from([0x80, 0, 0, 0x01].as_slice());

        let value = u32::from(field);

        assert_eq!(value, 0x80000001);
    }
}
