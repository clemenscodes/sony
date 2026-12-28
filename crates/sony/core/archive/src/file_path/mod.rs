mod error;

pub use error::FilePathError;

use alloc::string::{String, ToString};
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct FilePath {
    letters: String,
}

impl Layer for FilePath {
    type Layer = DomainLayer;
}

impl ValueObject for FilePath {}

impl FilePath {
    const SEPARATOR: char = '/';
    const BACKSLASH: char = '\\';

    pub fn letters(&self) -> &str {
        &self.letters
    }
}

impl TryFrom<&str> for FilePath {
    type Error = FilePathError;

    fn try_from(path: &str) -> Result<Self, Self::Error> {
        let letters = path.to_string();
        let backslash = path.contains(Self::BACKSLASH);
        let disc_root = path.starts_with(Self::SEPARATOR);
        if path.is_empty() || backslash || disc_root {
            return Err(FilePathError::FilePath { letters });
        }
        Ok(Self { letters })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_from_the_root_of_an_archive_is_its_letters() {
        let letters = "build/main/text1.pak";

        let path = FilePath::try_from(letters).unwrap();

        assert_eq!(path.letters(), letters);
    }

    #[test]
    fn an_empty_path_is_an_error() {
        let path = FilePath::try_from("");

        assert!(path.is_err());
    }

    #[test]
    fn a_path_from_the_root_of_a_disc_is_an_error() {
        let path = FilePath::try_from("/one.pak");

        let letters = String::from("/one.pak");
        assert_eq!(path.unwrap_err(), FilePathError::FilePath { letters });
    }

    #[test]
    fn a_path_with_a_backslash_is_an_error() {
        let path = FilePath::try_from(r"build\one.pak");

        assert!(path.is_err());
    }
}
