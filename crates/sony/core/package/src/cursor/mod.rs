use crate::Package;
use crate::file::File;
use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cursor<'package> {
    package: &'package Package,
    index: usize,
}

impl Layer for Cursor<'_> {
    type Layer = DomainLayer;
}

impl ValueObject for Cursor<'_> {}

impl<'package> From<&'package Package> for Cursor<'package> {
    fn from(package: &'package Package) -> Self {
        let index = 0;
        Self { package, index }
    }
}

impl Iterator for Cursor<'_> {
    type Item = File;

    fn next(&mut self) -> Option<Self::Item> {
        while self.index < self.package.record_count() {
            let index = self.index;
            self.index = usize::saturating_add(index, 1);
            if let Some(file) = self.package.maybe_file(index) {
                return Some(file);
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file::path::FilePath;
    use bytes::blob::Blob;

    #[test]
    fn every_file_of_a_package_comes_out_and_no_directory_does() {
        let file_path = FilePath::try_from("one.txt").unwrap();
        let file = File::from((file_path, Blob::from(vec![1, 2, 3])));
        let package_file_path = FilePath::try_from("deeper/other.bin").unwrap();
        let package_file = File::from((package_file_path, Blob::from(vec![7; 9])));
        let package = Package::from([file.clone(), package_file.clone()].as_slice());

        let cursor = Cursor::from(&package);

        let files: Vec<File> = cursor.collect();
        assert_eq!(files, vec![file, package_file]);
    }

    #[test]
    fn a_package_of_no_records_at_all_yields_no_file() {
        let files: [File; 0] = [];
        let package = Package::from(files.as_slice());

        let mut cursor = Cursor::from(&package);

        assert_eq!(cursor.next(), None);
    }
}
