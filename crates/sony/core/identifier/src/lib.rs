#![no_std]

extern crate alloc;

mod error;

pub mod digest;
pub mod message;

pub use error::IdentifierError;

use crate::digest::Digest;
use alloc::string::ToString;
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Identifier {
    checksum: u32,
}

impl Layer for Identifier {
    type Layer = DomainLayer;
}

impl ValueObject for Identifier {}

impl Identifier {
    const LETTERS: usize = 8;
}

impl From<&Digest> for Identifier {
    fn from(digest: &Digest) -> Self {
        let checksum = digest.compute_checksum();
        Self { checksum }
    }
}

impl TryFrom<&str> for Identifier {
    type Error = IdentifierError;

    fn try_from(identifier: &str) -> Result<Self, Self::Error> {
        let length_fit = identifier.len() == Self::LETTERS;
        let digit_fit = identifier.chars().all(|letter| letter.is_ascii_hexdigit());
        let case_fit = identifier
            .chars()
            .all(|letter| !letter.is_ascii_lowercase());
        let text = identifier.to_string();
        if !length_fit || !digit_fit || !case_fit {
            return Err(IdentifierError::Identifier { text });
        }
        let mut checksum: u32 = 0;
        for letter in identifier.bytes() {
            let digit = match letter < 0x3A {
                true => u32::from(letter) - 0x30,
                false => u32::from(letter) - 0x37,
            };
            checksum = (checksum << 4) | digit;
        }
        Ok(Self { checksum })
    }
}

impl fmt::Display for Identifier {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { checksum } = self;
        write!(formatter, "{checksum:08X}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    #[test]
    fn a_digest_yields_its_earliest_bytes_in_little_endian_order() {
        let mut bytes = [0xEE; Digest::LENGTH];
        bytes[..4].copy_from_slice(&[0x58, 0xAF, 0xFA, 0x32]);
        let digest = Digest::from(bytes);

        let identifier = Identifier::from(&digest);

        assert_eq!(identifier.to_string(), "32FAAF58");
    }

    #[test]
    fn a_text_of_eight_digits_comes_back_as_the_text() {
        let text = "00F0A1B2";

        let identifier = Identifier::try_from(text).unwrap();

        assert_eq!(identifier.to_string(), text);
    }

    #[test]
    fn a_text_in_lower_case_is_an_error() {
        let identifier = Identifier::try_from("32faaf58");

        let text = String::from("32faaf58");
        let error = IdentifierError::Identifier { text };
        assert_eq!(identifier.unwrap_err(), error);
    }

    #[test]
    fn a_text_of_too_few_digits_is_an_error() {
        let identifier = Identifier::try_from("32FAAF5");

        assert!(identifier.is_err());
    }

    #[test]
    fn a_letter_that_is_no_digit_is_an_error() {
        let identifier = Identifier::try_from("ZZZZZZZZ");

        assert!(identifier.is_err());
    }
}
