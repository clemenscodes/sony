#![no_std]

mod error;

pub use error::ContentIdentifierError;

use core::fmt;
use core::fmt::Write;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct ContentIdentifier {
    bytes: [u8; ContentIdentifier::LENGTH],
}

impl Layer for ContentIdentifier {
    type Layer = DomainLayer;
}

impl ValueObject for ContentIdentifier {}

impl ContentIdentifier {
    pub const LENGTH: usize = 48;

    const FIRST_LETTER: u8 = 0x20;
    const LAST_LETTER: u8 = 0x7E;

    pub fn bytes(&self) -> &[u8; Self::LENGTH] {
        &self.bytes
    }
}

impl Default for ContentIdentifier {
    fn default() -> Self {
        let bytes = [0; Self::LENGTH];
        Self { bytes }
    }
}

impl TryFrom<[u8; ContentIdentifier::LENGTH]> for ContentIdentifier {
    type Error = ContentIdentifierError;

    fn try_from(bytes: [u8; ContentIdentifier::LENGTH]) -> Result<Self, Self::Error> {
        let letters = Self::FIRST_LETTER..=Self::LAST_LETTER;
        for byte in bytes {
            if byte != 0 && !letters.contains(&byte) {
                return Err(ContentIdentifierError::Letter { byte });
            }
        }
        Ok(Self { bytes })
    }
}

impl fmt::Display for ContentIdentifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let letters = self.bytes.iter().take_while(|byte| **byte != 0);
        letters
            .copied()
            .map(char::from)
            .try_for_each(|letter| formatter.write_char(letter))
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use super::*;
    use alloc::string::ToString;

    #[test]
    fn a_content_identifier_reads_as_the_letters_in_front_of_its_zeroes() {
        let mut bytes = [0; ContentIdentifier::LENGTH];
        bytes[..12].copy_from_slice(b"UP9000-TEST_");

        let content_identifier = ContentIdentifier::try_from(bytes).unwrap();

        assert_eq!(content_identifier.to_string(), "UP9000-TEST_");
        assert_eq!(content_identifier.bytes(), &bytes);
    }

    #[test]
    fn a_byte_that_is_no_letter_is_an_error() {
        let mut bytes = [0; ContentIdentifier::LENGTH];
        bytes[3] = 0x7F;

        let content_identifier = ContentIdentifier::try_from(bytes);

        let error = ContentIdentifierError::Letter { byte: 0x7F };
        assert_eq!(content_identifier.unwrap_err(), error);
    }

    #[test]
    fn a_default_content_identifier_is_zeroes_and_reads_as_no_letter() {
        let content_identifier = ContentIdentifier::default();

        let text = content_identifier.to_string();

        assert_eq!(text, "");
    }
}
