use alloc::vec::{IntoIter, Vec};
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_name::{Name, NameError};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Names {
    names: Vec<Name>,
}

impl Layer for Names {
    type Layer = DomainLayer;
}

impl ValueObject for Names {}

impl Names {
    const TEXT: &'static str = include_str!("../../assets/names.txt");
}

impl TryFrom<&str> for Names {
    type Error = NameError;

    fn try_from(text: &str) -> Result<Self, Self::Error> {
        let mut names = Vec::new();
        for line in text.lines() {
            let line_text = line.trim();
            if line_text.is_empty() {
                continue;
            }
            let name = Name::try_from(line_text)?;
            names.push(name);
        }
        Ok(Self { names })
    }
}

impl TryFrom<()> for Names {
    type Error = NameError;

    fn try_from(_: ()) -> Result<Self, Self::Error> {
        Self::try_from(Self::TEXT)
    }
}

impl IntoIterator for Names {
    type Item = Name;
    type IntoIter = IntoIter<Name>;

    fn into_iter(self) -> Self::IntoIter {
        self.names.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_line_with_a_text_is_a_name() {
        let names = Names::try_from("sendto\n\n  recvfrom  \n").unwrap();

        let texts: Vec<Name> = names.into_iter().collect();

        assert_eq!(texts.len(), 2);
        assert_eq!(texts[1].text(), "recvfrom");
    }

    #[test]
    fn a_line_that_is_no_name_is_an_error() {
        let names = Names::try_from("sendto\nrecv from");

        assert!(names.is_err());
    }

    #[test]
    fn every_line_of_the_file_is_a_name() {
        let names = Names::try_from(()).unwrap();

        let name = Name::try_from("sendto").unwrap();
        assert!(names.names.contains(&name));
    }

    #[test]
    fn the_file_has_every_name_the_dictionary_was_made_of() {
        let names = Names::try_from(()).unwrap();

        assert_eq!(names.names.len(), 3792);
    }
}
