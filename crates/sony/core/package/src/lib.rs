#![no_std]

extern crate alloc;

mod error;

pub mod ciphertext;
pub mod file;
pub mod header;
pub mod metadata;
pub mod record;

pub use error::PackageError;

use crate::ciphertext::Ciphertext;
use crate::file::File;
use crate::file::path::FilePath;
use crate::header::Header;
use crate::record::Record;
use alloc::vec::Vec;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_blob::Blob;
use sony_core_content_identifier::ContentIdentifier;
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Package {
    header: Header,
    contents: Blob,
    records: Vec<Record>,
}

impl Layer for Package {
    type Layer = DomainLayer;
}

impl ValueObject for Package {}

impl Package {
    pub const KEY: [u8; 16] = [
        0x2E, 0x7B, 0x71, 0xD7, 0xC9, 0xC9, 0xA1, 0x4E, 0xA3, 0x22, 0x1F, 0x18, 0x88, 0x28, 0xB8,
        0xF8,
    ];

    const LETTERS: usize = 256;

    pub fn content_identifier(&self) -> &ContentIdentifier {
        self.header.content_identifier()
    }

    pub fn vector(&self) -> &[u8; Header::VECTOR] {
        self.header.vector()
    }

    pub fn contents(&self) -> &[u8] {
        self.contents.bytes()
    }

    pub fn extract_files(&self) -> impl Iterator<Item = File> {
        self.records.iter().filter_map(|record| {
            let path = record.maybe_path()?.clone();
            let offset = record.offset();
            let file_end = offset + record.length();
            let chunk = self.contents.bytes().get(offset..file_end);
            let bytes = chunk.unwrap_or_default().to_vec();
            Some(File::from((path, bytes)))
        })
    }

    pub fn compose_blob(&self, ciphertext: &[u8]) -> Blob {
        let header_bytes = <[u8; Header::LENGTH]>::from(&self.header);
        let bytes = [header_bytes.as_slice(), ciphertext].concat();
        Blob::from(bytes)
    }

    fn try_read_records(count: usize, contents: &Blob) -> Result<Vec<Record>, PackageError> {
        let offset = 0;
        let length = count.saturating_mul(Record::LENGTH);
        let table = contents.try_read_chunk(offset, length);
        let table = table.or(Err(PackageError::Contents { offset, length }))?;
        let mut records = Vec::with_capacity(count);
        let (record_chunks, _) = table.as_chunks::<{ Record::LENGTH }>();
        for record_bytes in record_chunks {
            let field = Field::from(record_bytes.as_slice());
            let record = Self::try_read_record(&field, contents)?;
            records.push(record);
        }
        Ok(records)
    }

    fn try_read_record(
        field: &Field<{ Record::LENGTH }>,
        contents: &Blob,
    ) -> Result<Record, PackageError> {
        let record = Record::try_from(field)?;
        let letters = record.name_length();
        if letters > Self::LETTERS {
            return Err(PackageError::Name { letters });
        }
        let name_offset = record.name_offset();
        let name = Self::try_read_contents(contents, name_offset, letters)?;
        let offset = record.offset();
        let length = record.length();
        if length != 0 {
            Self::try_read_contents(contents, offset, length)?;
            if name_offset == offset {
                return Err(PackageError::Offset { offset });
            }
        }
        if record.is_directory() {
            return Ok(record);
        }
        let path = FilePath::try_from(name)?;
        Ok(record.write_path(path))
    }

    fn try_read_contents(
        contents: &Blob,
        offset: usize,
        length: usize,
    ) -> Result<&[u8], PackageError> {
        let chunk = contents.try_read_chunk(offset, length);
        chunk.or(Err(PackageError::Contents { offset, length }))
    }
}

impl From<Vec<File>> for Package {
    fn from(files: Vec<File>) -> Self {
        let count = files.len();
        let mut names = Vec::new();
        for file in &files {
            names.extend_from_slice(file.path().letters().as_bytes());
        }
        let mut name_offset = count * Record::LENGTH;
        let mut offset = name_offset + names.len();
        let mut records = Vec::with_capacity(count);
        let mut contents = Vec::new();
        for file in &files {
            let path = file.path().clone();
            let record = Record::from((path, name_offset, offset, file.bytes().len()));
            contents.extend(<[u8; Record::LENGTH]>::from(&record));
            name_offset += record.name_length();
            offset += record.length();
            records.push(record);
        }
        contents.extend(names);
        for file in &files {
            contents.extend_from_slice(file.bytes());
        }
        let header = Header::from((count, contents.len()));
        let contents = Blob::from(contents);
        Self {
            header,
            contents,
            records,
        }
    }
}

impl TryFrom<(&Ciphertext, Vec<u8>)> for Package {
    type Error = PackageError;

    fn try_from((ciphertext, contents): (&Ciphertext, Vec<u8>)) -> Result<Self, Self::Error> {
        let header = *ciphertext.header();
        let contents = Blob::from(contents);
        let records = Self::try_read_records(header.file_count(), &contents)?;
        Ok(Self {
            header,
            contents,
            records,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::file::path::FilePathError;
    use crate::record::RecordError;
    use alloc::string::String;
    use alloc::vec;

    mod fixture {
        use super::*;

        pub(super) fn file_factory() -> File {
            let path = FilePath::try_from("USRDIR/one.bin").unwrap();
            File::from((path, vec![1, 2, 3, 4]))
        }

        pub(super) fn contents_factory() -> Blob {
            Blob::from([0; 0x58].as_slice())
                .write_chunk(0x00, &[0, 0, 0, 0x40, 0, 0, 0, 6])
                .write_chunk(0x1B, &[4])
                .write_chunk(0x20, &[0, 0, 0, 0x46, 0, 0, 0, 14])
                .write_chunk(0x28, &[0, 0, 0, 0, 0, 0, 0, 0x54])
                .write_chunk(0x30, &[0, 0, 0, 0, 0, 0, 0, 4])
                .write_chunk(0x38, &[0, 0, 0, 3])
                .write_chunk(0x40, b"USRDIRUSRDIR/one.bin")
                .write_chunk(0x54, &[1, 2, 3, 4])
        }

        pub(super) fn ciphertext_factory(contents: &Blob) -> Ciphertext {
            let header = Header::from((2, contents.length()));
            let header_bytes = <[u8; Header::LENGTH]>::from(&header);
            let bytes = [header_bytes.as_slice(), contents.bytes()].concat();
            Ciphertext::try_from(Blob::from(bytes)).unwrap()
        }
    }

    #[test]
    fn a_package_composed_of_files_reads_back_as_its_files() {
        let path = FilePath::try_from("one.txt").unwrap();
        let file = File::from((path, vec![7; 9]));
        let files = vec![fixture::file_factory(), file];

        let package = Package::from(files.clone());

        let blob = package.compose_blob(package.contents());
        let ciphertext = Ciphertext::try_from(blob).unwrap();
        let contents = ciphertext.bytes().to_vec();
        let package_copy = Package::try_from((&ciphertext, contents)).unwrap();
        let files_copy: Vec<File> = package_copy.extract_files().collect();
        assert_eq!(files_copy, files);
        assert_eq!(package_copy, package);
        assert_eq!(package.vector(), &[0; Header::VECTOR]);
    }

    #[test]
    fn a_directory_is_no_file_of_a_package() {
        let contents = fixture::contents_factory();
        let ciphertext = fixture::ciphertext_factory(&contents);

        let package = Package::try_from((&ciphertext, Vec::from(contents))).unwrap();

        let files: Vec<File> = package.extract_files().collect();
        assert_eq!(files, vec![fixture::file_factory()]);
        assert_eq!(package.content_identifier(), &ContentIdentifier::default());
    }

    #[test]
    fn a_table_of_records_longer_than_the_contents_is_an_error() {
        let contents = fixture::contents_factory();
        let ciphertext = fixture::ciphertext_factory(&contents);

        let package = Package::try_from((&ciphertext, vec![0; 8]));

        let offset: usize = 0;
        let length: usize = 0x40;
        let error = PackageError::Contents { offset, length };
        assert_eq!(package.unwrap_err(), error);
    }

    #[test]
    fn a_record_of_another_kind_is_an_error() {
        let contents = fixture::contents_factory().write_chunk(0x1B, &[99]);
        let ciphertext = fixture::ciphertext_factory(&contents);

        let package = Package::try_from((&ciphertext, Vec::from(contents)));

        let record = RecordError::Kind { kind: 99 };
        assert_eq!(package.unwrap_err(), PackageError::Record { record });
    }

    #[test]
    fn a_name_longer_than_any_name_is_an_error() {
        let contents = fixture::contents_factory().write_chunk(0x06, &[1, 0x2C]);
        let ciphertext = fixture::ciphertext_factory(&contents);

        let package = Package::try_from((&ciphertext, Vec::from(contents)));

        let letters: usize = 300;
        assert_eq!(package.unwrap_err(), PackageError::Name { letters });
    }

    #[test]
    fn a_name_past_the_contents_is_an_error() {
        let contents = fixture::contents_factory().write_chunk(0x02, &[1, 0]);
        let ciphertext = fixture::ciphertext_factory(&contents);

        let package = Package::try_from((&ciphertext, Vec::from(contents)));

        let offset: usize = 0x100;
        let length: usize = 6;
        let error = PackageError::Contents { offset, length };
        assert_eq!(package.unwrap_err(), error);
    }

    #[test]
    fn a_file_past_the_contents_is_an_error() {
        let contents = fixture::contents_factory().write_chunk(0x36, &[4, 0]);
        let ciphertext = fixture::ciphertext_factory(&contents);

        let package = Package::try_from((&ciphertext, Vec::from(contents)));

        let offset: usize = 0x54;
        let length: usize = 0x400;
        let error = PackageError::Contents { offset, length };
        assert_eq!(package.unwrap_err(), error);
    }

    #[test]
    fn a_name_and_a_file_at_the_same_offset_are_an_error() {
        let contents = fixture::contents_factory().write_chunk(0x2F, &[0x46]);
        let ciphertext = fixture::ciphertext_factory(&contents);

        let package = Package::try_from((&ciphertext, Vec::from(contents)));

        let offset: usize = 0x46;
        assert_eq!(package.unwrap_err(), PackageError::Offset { offset });
    }

    #[test]
    fn a_name_that_is_no_file_path_is_an_error() {
        let contents = fixture::contents_factory().write_chunk(0x27, &[0]);
        let ciphertext = fixture::ciphertext_factory(&contents);

        let package = Package::try_from((&ciphertext, Vec::from(contents)));

        let letters = String::new();
        let file_path = FilePathError::FilePath { letters };
        assert_eq!(package.unwrap_err(), PackageError::FilePath { file_path });
    }
}
