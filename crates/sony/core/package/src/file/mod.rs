pub mod path;

use crate::file::path::FilePath;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct File {
    path: FilePath,
    bytes: Vec<u8>,
}

impl Layer for File {
    type Layer = DomainLayer;
}

impl ValueObject for File {}

impl File {
    pub fn path(&self) -> &FilePath {
        &self.path
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl From<(FilePath, Vec<u8>)> for File {
    fn from((path, bytes): (FilePath, Vec<u8>)) -> Self {
        Self { path, bytes }
    }
}

impl From<File> for Vec<u8> {
    fn from(file: File) -> Self {
        file.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    #[test]
    fn a_file_yields_its_bytes() {
        let path = FilePath::try_from("one.txt").unwrap();
        let file = File::from((path, vec![1, 2]));

        let bytes = Vec::from(file);

        assert_eq!(bytes, vec![1, 2]);
    }
}
