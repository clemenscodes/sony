use crate::archives::ArchiveError;
use crate::archives::contents::Contents;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Inspection {
    archive: Vec<u8>,
}

impl Layer for Inspection {
    type Layer = ApplicationLayer;
}

impl Query for Inspection {
    type Output = Result<Contents, ArchiveError>;
}

impl From<Vec<u8>> for Inspection {
    fn from(archive: Vec<u8>) -> Self {
        Self { archive }
    }
}

impl From<Inspection> for Vec<u8> {
    fn from(inspection: Inspection) -> Self {
        inspection.archive
    }
}
