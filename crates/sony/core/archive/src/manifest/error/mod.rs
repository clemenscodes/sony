use crate::file_path::FilePathError;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ManifestError {
    Manifest { count: usize },
    FilePath { file_path: FilePathError },
}

impl Layer for ManifestError {
    type Layer = DomainLayer;
}

impl From<FilePathError> for ManifestError {
    fn from(file_path: FilePathError) -> Self {
        Self::FilePath { file_path }
    }
}
