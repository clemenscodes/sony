use crate::file::path::FilePathError;
use crate::record::RecordError;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PackageError {
    Name { letters: usize },
    Contents { offset: usize, length: usize },
    Offset { offset: usize },
    FilePath { file_path: FilePathError },
    Record { record: RecordError },
}

impl Layer for PackageError {
    type Layer = DomainLayer;
}

impl From<FilePathError> for PackageError {
    fn from(file_path: FilePathError) -> Self {
        Self::FilePath { file_path }
    }
}

impl From<RecordError> for PackageError {
    fn from(record: RecordError) -> Self {
        Self::Record { record }
    }
}
