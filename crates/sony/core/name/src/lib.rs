#![no_std]

extern crate alloc;

mod error;

pub use error::NameError;

use alloc::string::{String, ToString};
use core::fmt;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Name {
    text: String,
}

impl Layer for Name {
    type Layer = DomainLayer;
}

impl ValueObject for Name {}

impl Name {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl TryFrom<&str> for Name {
    type Error = NameError;

    fn try_from(name: &str) -> Result<Self, Self::Error> {
        let letters = name
            .chars()
            .all(|letter| letter.is_ascii_alphanumeric() || letter == '_');
        let text = name.to_string();
        if name.is_empty() || !letters {
            return Err(NameError::Name { text });
        }
        Ok(Self { text })
    }
}

impl fmt::Display for Name {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.text, formatter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_of_letters_digits_and_underscores_reads_as_its_text() {
        let text = "cellHttpUtilBase64_Encoder";

        let name = Name::try_from(text).unwrap();

        assert_eq!(name.text(), text);
        assert_eq!(name.to_string(), text);
    }

    #[test]
    fn a_text_with_a_blank_is_an_error() {
        let name = Name::try_from("cell Http");

        let text = String::from("cell Http");
        assert_eq!(name.unwrap_err(), NameError::Name { text });
    }

    #[test]
    fn an_empty_text_is_an_error() {
        let name = Name::try_from("");

        let text = String::new();
        assert_eq!(name.unwrap_err(), NameError::Name { text });
    }

    #[test]
    fn a_letter_outside_ascii_is_an_error() {
        let name = Name::try_from("cellHütte");

        assert!(name.is_err());
    }

    #[test]
    fn the_case_of_a_letter_is_part_of_the_name() {
        let name = Name::try_from("sendto").unwrap();

        let name_candidate = Name::try_from("sendTo").unwrap();

        assert_ne!(name, name_candidate);
    }

    #[test]
    fn a_name_may_begin_with_an_underscore() {
        let text = "_cellSpursWorkloadFlagReceiver";

        let name = Name::try_from(text).unwrap();

        assert_eq!(name.text(), text);
    }
}
