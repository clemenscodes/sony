mod error;

pub mod content;

pub use error::EdataError;

use crate::licenses::klicensee::Klicensee;
use crate::licenses::verification::content::Content;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::Query;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Verification {
    edata: Vec<u8>,
    klicensee: Klicensee,
}

impl Layer for Verification {
    type Layer = ApplicationLayer;
}

impl Query for Verification {
    type Output = Result<Content, EdataError>;
}

impl Verification {
    pub(crate) fn edata(&self) -> &[u8] {
        &self.edata
    }

    pub(crate) fn klicensee(&self) -> &Klicensee {
        &self.klicensee
    }
}

impl From<(Vec<u8>, Klicensee)> for Verification {
    fn from((edata, klicensee): (Vec<u8>, Klicensee)) -> Self {
        Self { edata, klicensee }
    }
}
