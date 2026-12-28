use crate::archives::ArchiveError;
use crate::file::File;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Composition {
    files: Vec<File>,
}

impl Layer for Composition {
    type Layer = ApplicationLayer;
}

impl Query for Composition {
    type Output = Result<Vec<u8>, ArchiveError>;
}

impl Composition {
    pub(crate) fn files(&self) -> &[File] {
        &self.files
    }
}

impl From<Vec<File>> for Composition {
    fn from(files: Vec<File>) -> Self {
        Self { files }
    }
}
