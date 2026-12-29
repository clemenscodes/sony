mod error;

pub mod composition;
pub mod contents;
pub mod inspection;

pub use error::PackageError;

use crate::packages::composition::Composition;
use crate::packages::contents::Contents;
use crate::packages::inspection::Inspection;
use crate::port::stream_cipher::StreamCipher;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::{Query, SynchronousQueryHandler};
use sony_core_blob::Blob;
use sony_core_package::Package;
use sony_core_package::ciphertext::Ciphertext;
use sony_core_package::file::File;
use sony_core_package::file::path::FilePath;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Packages<StreamCipherType> {
    stream_cipher: StreamCipherType,
}

impl<StreamCipherType> Layer for Packages<StreamCipherType> {
    type Layer = ApplicationLayer;
}

impl<StreamCipherType> ApplicationService for Packages<StreamCipherType> {}

impl<StreamCipherType: StreamCipher> From<StreamCipherType> for Packages<StreamCipherType> {
    fn from(stream_cipher: StreamCipherType) -> Self {
        Self { stream_cipher }
    }
}

impl<StreamCipherType: StreamCipher> SynchronousQueryHandler<Inspection>
    for Packages<StreamCipherType>
{
    fn resolve_query(&self, inspection: Inspection) -> <Inspection as Query>::Output {
        let Self { stream_cipher } = self;
        let blob = Blob::from(Vec::from(inspection));
        let ciphertext = Ciphertext::try_from(blob)?;
        let vector = ciphertext.vector();
        let bytes = stream_cipher.transform_bytes(&Package::KEY, vector, ciphertext.bytes());
        let package = Package::try_from((&ciphertext, bytes))?;
        let entry_count = ciphertext.metadata().entry_count();
        Ok(Contents::from((package, entry_count)))
    }
}

impl<StreamCipherType: StreamCipher> SynchronousQueryHandler<Composition>
    for Packages<StreamCipherType>
{
    fn resolve_query(&self, composition: Composition) -> <Composition as Query>::Output {
        let Self { stream_cipher } = self;
        let mut files = Vec::new();
        for composition_file in Vec::from(composition) {
            let path = FilePath::try_from(composition_file.path())?;
            let bytes = Vec::from(composition_file);
            let file = File::from((path, bytes));
            files.push(file);
        }
        let package = Package::from(files);
        let vector = package.vector();
        let bytes = stream_cipher.transform_bytes(&Package::KEY, vector, package.contents());
        let blob = package.compose_blob(&bytes);
        Ok(Vec::from(blob))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file;
    use crate::port::stream_cipher;

    mod fixture {
        use super::*;

        pub(super) fn packages_factory() -> Packages<stream_cipher::tests::helper::StreamCipher> {
            Packages::from(stream_cipher::tests::helper::StreamCipher)
        }

        pub(super) fn files_factory() -> Vec<file::File> {
            vec![
                file::File::from((String::from("one.txt"), vec![1, 2, 3])),
                file::File::from((String::from("USRDIR/two.bin"), vec![7; 9])),
            ]
        }

        pub(super) fn package_factory() -> Vec<u8> {
            let composition = Composition::from(files_factory());
            packages_factory().resolve_query(composition).unwrap()
        }
    }

    #[test]
    fn the_files_of_a_composition_come_out_of_its_package() {
        let packages = fixture::packages_factory();
        let mut package = fixture::package_factory();
        package[0x30..0x3C].copy_from_slice(b"UP9000-TEST_");

        let contents = packages.resolve_query(Inspection::from(package)).unwrap();

        let files: Vec<file::File> = contents.extract_files().collect();
        assert_eq!(files, fixture::files_factory());
        assert_eq!(contents.content_identifier(), "UP9000-TEST_");
        assert_eq!(contents.entry_count(), 0);
    }

    #[test]
    fn a_composition_with_a_path_that_is_no_path_is_an_error() {
        let packages = fixture::packages_factory();
        let file = file::File::from((String::from("../one.txt"), Vec::new()));

        let package = packages.resolve_query(Composition::from(vec![file]));

        let letters = String::from("../one.txt");
        assert_eq!(package.unwrap_err(), PackageError::FilePath { letters });
    }

    #[test]
    fn a_file_shorter_than_a_header_is_an_error() {
        let packages = fixture::packages_factory();

        let contents = packages.resolve_query(Inspection::from(vec![0x7F]));

        let byte_count: usize = 1;
        assert_eq!(
            contents.unwrap_err(),
            PackageError::HeaderLength { byte_count }
        );
    }

    #[test]
    fn a_package_that_counts_too_many_records_is_an_error() {
        let packages = fixture::packages_factory();
        let mut package = fixture::package_factory();
        package[0x14] = 1;

        let contents = packages.resolve_query(Inspection::from(package));

        let offset: usize = 0;
        let length: usize = 0x20000040;
        assert_eq!(
            contents.unwrap_err(),
            PackageError::Contents { offset, length }
        );
    }

    #[test]
    fn a_composition_without_files_reads_back_as_a_package_without_files() {
        let packages = fixture::packages_factory();
        let composition = Composition::from(Vec::new());

        let package = packages.resolve_query(composition).unwrap();

        let contents = packages.resolve_query(Inspection::from(package)).unwrap();
        assert_eq!(contents.extract_files().count(), 0);
        assert_eq!(contents.entry_count(), 0);
    }
}
