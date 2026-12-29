mod error;

pub use error::ManifestError;

use crate::file_path::FilePath;
use alloc::string::String;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_blob::Blob;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Manifest {
    paths: Vec<FilePath>,
}

impl Layer for Manifest {
    type Layer = DomainLayer;
}

impl ValueObject for Manifest {}

impl Manifest {
    pub fn try_select_path(&self, index: usize) -> Result<&FilePath, ManifestError> {
        let count = index;
        let path_index = index.checked_sub(1);
        let path = path_index.and_then(|path_index| self.paths.get(path_index));
        path.ok_or(ManifestError::Manifest { count })
    }

    pub fn count(&self) -> usize {
        self.paths.len()
    }
}

impl TryFrom<&Blob> for Manifest {
    type Error = ManifestError;

    fn try_from(blob: &Blob) -> Result<Self, Self::Error> {
        let text = str::from_utf8(blob.bytes());
        let Ok(text) = text else {
            let count = blob.length();
            return Err(ManifestError::Manifest { count });
        };
        let mut paths = Vec::new();
        for line in text.lines() {
            if line.is_empty() {
                continue;
            }
            let path = FilePath::try_from(line)?;
            paths.push(path);
        }
        Ok(Self { paths })
    }
}

impl From<Vec<FilePath>> for Manifest {
    fn from(paths: Vec<FilePath>) -> Self {
        Self { paths }
    }
}

impl From<&Manifest> for Blob {
    fn from(manifest: &Manifest) -> Self {
        let letters: Vec<&str> = manifest.paths.iter().map(FilePath::letters).collect();
        let text: String = letters.join("\n");
        Self::from(text.into_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file_path::FilePathError;
    use alloc::vec;

    #[test]
    fn a_manifest_goes_out_to_bytes_and_comes_back_the_same() {
        let path = FilePath::try_from("one.pak").unwrap();
        let path_candidate = FilePath::try_from("build/two.pak").unwrap();
        let manifest = Manifest::from(vec![path, path_candidate]);

        let blob = Blob::from(&manifest);

        assert_eq!(blob.bytes(), b"one.pak\nbuild/two.pak");
        assert_eq!(Manifest::try_from(&blob).unwrap(), manifest);
    }

    #[test]
    fn the_earliest_file_is_the_earliest_path() {
        let blob = Blob::from(b"one.pak\n\ntwo.pak\n".as_slice());
        let manifest = Manifest::try_from(&blob).unwrap();

        let path = manifest.try_select_path(1).unwrap();

        assert_eq!(path.letters(), "one.pak");
        assert_eq!(manifest.count(), 2);
    }

    #[test]
    fn an_index_without_a_path_is_an_error() {
        let manifest = Manifest::from(Vec::new());

        let outcomes = [0, 9].map(|index| manifest.try_select_path(index));

        let errors = [0, 9].map(|count| Err(ManifestError::Manifest { count }));
        assert_eq!(outcomes, errors);
    }

    #[test]
    fn bytes_that_are_no_letters_are_an_error() {
        let blob = Blob::from([0xFF, 0xFE].as_slice());

        let manifest = Manifest::try_from(&blob);

        let count: usize = 2;
        assert_eq!(manifest.unwrap_err(), ManifestError::Manifest { count });
    }

    #[test]
    fn a_line_that_is_no_path_is_an_error() {
        let blob = Blob::from(b"/one.pak".as_slice());

        let manifest = Manifest::try_from(&blob);

        let letters = String::from("/one.pak");
        let file_path = FilePathError::FilePath { letters };
        assert_eq!(manifest.unwrap_err(), ManifestError::from(file_path));
    }

    #[test]
    fn a_line_may_end_with_a_carriage_return() {
        let blob = Blob::from(b"one.pak\r\ntwo.pak".as_slice());

        let manifest = Manifest::try_from(&blob).unwrap();

        let paths = ["one.pak", "two.pak"].map(|letters| FilePath::try_from(letters).unwrap());
        assert_eq!(manifest, Manifest::from(Vec::from(paths)));
    }
}
