use crate::archives::ArchiveError;
use crate::archives::contents::Contents;
use crate::file::File;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Extraction<'contents> {
    contents: &'contents Contents,
    index: usize,
}

impl Layer for Extraction<'_> {
    type Layer = ApplicationLayer;
}

impl Query for Extraction<'_> {
    type Output = Result<File, ArchiveError>;
}

impl<'contents> Extraction<'contents> {
    pub(crate) fn contents(&self) -> &'contents Contents {
        self.contents
    }

    pub(crate) fn index(&self) -> usize {
        self.index
    }
}

impl<'contents> From<(&'contents Contents, usize)> for Extraction<'contents> {
    fn from((contents, index): (&'contents Contents, usize)) -> Self {
        Self { contents, index }
    }
}
