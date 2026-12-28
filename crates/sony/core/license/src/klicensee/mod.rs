use crate::seed::Seed;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Klicensee {
    bytes: [u8; Klicensee::LENGTH],
}

impl Layer for Klicensee {
    type Layer = DomainLayer;
}

impl ValueObject for Klicensee {}

impl Klicensee {
    pub const LENGTH: usize = 16;

    const ROUNDS: usize = 5;

    const ORDER: [u8; Klicensee::LENGTH] = [
        0x0C, 0x03, 0x06, 0x04, 0x01, 0x0B, 0x0F, 0x08, 0x02, 0x07, 0x00, 0x05, 0x0A, 0x0E, 0x0D,
        0x09,
    ];

    const MASK: [u8; Klicensee::LENGTH] = [
        0xA9, 0x3E, 0x1F, 0xD6, 0x7C, 0x55, 0xA3, 0x29, 0xB7, 0x5F, 0xDD, 0xA6, 0x2A, 0x95, 0xC7,
        0xA5,
    ];

    const SUBTRAHEND: [u8; Klicensee::LENGTH] = [
        0x67, 0xD4, 0x5D, 0xA3, 0x29, 0x6D, 0x00, 0x6A, 0x4E, 0x7C, 0x53, 0x7B, 0xF5, 0x53, 0x8C,
        0x74,
    ];

    pub fn bytes(&self) -> &[u8; Self::LENGTH] {
        &self.bytes
    }

    fn mask_key(key: [u8; Klicensee::LENGTH]) -> [u8; Klicensee::LENGTH] {
        let mut bytes = key;
        for (byte, mask) in bytes.iter_mut().zip(Self::MASK) {
            *byte ^= mask;
        }
        bytes
    }

    fn mix_key(key: [u8; Klicensee::LENGTH]) -> [u8; Klicensee::LENGTH] {
        let mut bytes = key;
        for order in (1..Self::LENGTH).rev() {
            let index = usize::from(Self::ORDER[order]);
            let mask_index = usize::from(Self::ORDER[order - 1]);
            bytes[index] ^= bytes[mask_index];
        }
        bytes
    }

    fn subtract_subtrahend(key: [u8; Klicensee::LENGTH]) -> [u8; Klicensee::LENGTH] {
        let mut bytes = key;
        let mut borrow: u8 = 0;
        for order in Self::ORDER {
            let index = usize::from(order);
            let value = bytes[index].wrapping_sub(borrow);
            let subtrahend = Self::SUBTRAHEND[index];
            if borrow != 1 || value != u8::MAX {
                borrow = u8::from(value < subtrahend);
            }
            bytes[index] = value.wrapping_sub(subtrahend);
        }
        bytes
    }
}

impl From<&Seed> for Klicensee {
    fn from(seed: &Seed) -> Self {
        let mut bytes = *seed.bytes();
        for _ in 0..Self::ROUNDS {
            bytes = Self::mask_key(bytes);
            bytes = Self::mix_key(bytes);
            bytes = Self::subtract_subtrahend(bytes);
        }
        Self { bytes }
    }
}

impl From<[u8; Klicensee::LENGTH]> for Klicensee {
    fn from(bytes: [u8; Klicensee::LENGTH]) -> Self {
        Self { bytes }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_of_zeroes_borrows_across_a_byte_that_is_already_the_highest() {
        let key = [0; Klicensee::LENGTH];

        let bytes = Klicensee::subtract_subtrahend(key);

        let expectation = [
            0x98, 0x2B, 0xA2, 0x5C, 0xD6, 0x92, 0xFF, 0x95, 0xB1, 0x83, 0xAC, 0x84, 0x0B, 0xAC,
            0x73, 0x8B,
        ];
        assert_eq!(bytes, expectation);
    }

    #[test]
    fn two_seeds_yield_two_klicensees() {
        let seed = Seed::from([0; Seed::LENGTH]);
        let seed_copy = Seed::from([1; Seed::LENGTH]);

        let klicensee = Klicensee::from(&seed);

        let klicensee_copy = Klicensee::from(&seed_copy);
        assert_ne!(klicensee, klicensee_copy);
    }

    #[test]
    fn a_klicensee_has_the_bytes_it_is_made_from() {
        let bytes = [0x5A; Klicensee::LENGTH];

        let klicensee = Klicensee::from(bytes);

        assert_eq!(klicensee.bytes(), &bytes);
    }
}
