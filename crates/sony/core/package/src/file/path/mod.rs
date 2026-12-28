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
    const PARENT: &'static str = "..";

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
        let parent = path
            .split(Self::SEPARATOR)
            .any(|letters| letters == Self::PARENT);
        if path.is_empty() || backslash || disc_root || parent {
            return Err(FilePathError::FilePath { letters });
        }
        Ok(Self { letters })
    }
}

impl TryFrom<&[u8]> for FilePath {
    type Error = FilePathError;

    fn try_from(name: &[u8]) -> Result<Self, Self::Error> {
        let letters = str::from_utf8(name).or(Err(FilePathError::Letters));
        letters.and_then(Self::try_from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_under_the_installation_directory_is_its_letters() {
        let letters = "USRDIR/EBOOT.BIN";

        let path = FilePath::try_from(letters.as_bytes()).unwrap();

        assert_eq!(path.letters(), letters);
    }

    #[test]
    fn a_path_that_leaves_the_installation_directory_is_an_error() {
        let paths = ["", "/one.bin", r"USRDIR\one.bin", "USRDIR/../one.bin"];

        let outcomes = paths.map(FilePath::try_from);

        for (path, outcome) in paths.into_iter().zip(outcomes) {
            let letters = String::from(path);
            assert_eq!(outcome.unwrap_err(), FilePathError::FilePath { letters });
        }
    }

    #[test]
    fn bytes_that_are_no_letters_are_an_error() {
        let path = FilePath::try_from([0xFF, 0xFE].as_slice());

        assert_eq!(path.unwrap_err(), FilePathError::Letters);
    }
}
