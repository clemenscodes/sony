mod error;
mod kind;

pub use error::RecordError;

use crate::file::path::FilePath;
use crate::record::kind::Kind;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Record {
    kind: Kind,
    name_offset: usize,
    name_length: usize,
    offset: usize,
    length: usize,
    path: Option<FilePath>,
}

impl Layer for Record {
    type Layer = DomainLayer;
}

impl ValueObject for Record {}

impl Record {
    pub(crate) const LENGTH: usize = 0x20;

    pub(crate) fn name_offset(&self) -> usize {
        self.name_offset
    }

    pub(crate) fn name_length(&self) -> usize {
        self.name_length
    }

    pub(crate) fn offset(&self) -> usize {
        self.offset
    }

    pub(crate) fn length(&self) -> usize {
        self.length
    }

    pub(crate) fn is_directory(&self) -> bool {
        self.kind == Kind::Directory
    }

    pub(crate) fn maybe_path(&self) -> Option<&FilePath> {
        self.path.as_ref()
    }

    pub(crate) fn write_path(self, file_path: FilePath) -> Self {
        let path = Some(file_path);
        Self { path, ..self }
    }
}

impl From<(FilePath, usize, usize, usize)> for Record {
    fn from((path, name_offset, offset, length): (FilePath, usize, usize, usize)) -> Self {
        let kind = Kind::File;
        let name_length = path.letters().len();
        let path = Some(path);
        Self {
            kind,
            name_offset,
            name_length,
            offset,
            length,
            path,
        }
    }
}

impl From<&Record> for [u8; Record::LENGTH] {
    fn from(record: &Record) -> Self {
        let name_offset: Field<4> = Field::from(record.name_offset);
        let name_length: Field<4> = Field::from(record.name_length);
        let offset: Field<8> = Field::from(record.offset);
        let length: Field<8> = Field::from(record.length);
        let mut bytes = [0; Record::LENGTH];
        bytes[0x00..0x04].copy_from_slice(name_offset.bytes());
        bytes[0x04..0x08].copy_from_slice(name_length.bytes());
        bytes[0x08..0x10].copy_from_slice(offset.bytes());
        bytes[0x10..0x18].copy_from_slice(length.bytes());
        bytes[0x1B] = u8::from(record.kind);
        bytes
    }
}

impl TryFrom<&Field<{ Record::LENGTH }>> for Record {
    type Error = RecordError;

    fn try_from(field: &Field<{ Record::LENGTH }>) -> Result<Self, Self::Error> {
        let record_bytes = field.bytes();
        let kind: Field<4> = Field::from(&record_bytes[0x18..0x1C]);
        let kind = Kind::try_from(kind)?;
        let name_offset: Field<4> = Field::from(&record_bytes[0x00..0x04]);
        let name_offset = usize::from(name_offset);
        let name_length: Field<4> = Field::from(&record_bytes[0x04..0x08]);
        let name_length = usize::from(name_length);
        let offset: Field<8> = Field::from(&record_bytes[0x08..0x10]);
        let offset = usize::from(offset);
        let length: Field<8> = Field::from(&record_bytes[0x10..0x18]);
        let length = usize::from(length);
        let path = None;
        Ok(Self {
            kind,
            name_offset,
            name_length,
            offset,
            length,
            path,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_field_of_a_record_has_its_offset() {
        let path = FilePath::try_from("one.txt").unwrap();
        let record = Record::from((
            path.clone(),
            0x01020304,
            0x05060708090A0B0C,
            0x0D0E0F1011121314,
        ));

        let bytes = <[u8; Record::LENGTH]>::from(&record);

        let expectation = [
            1, 2, 3, 4, 0, 0, 0, 7, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 0,
            0, 0, 3, 0, 0, 0, 0,
        ];
        let field = Field::from(bytes.as_slice());
        let record_copy = Record::try_from(&field).unwrap();
        assert_eq!(bytes, expectation);
        assert_eq!(record_copy.write_path(path), record);
    }
}
