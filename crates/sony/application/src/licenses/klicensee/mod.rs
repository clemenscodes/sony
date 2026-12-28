use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Klicensee {
    bytes: [u8; 16],
}

impl Layer for Klicensee {
    type Layer = ApplicationLayer;
}

impl Klicensee {
    pub fn bytes(&self) -> &[u8; 16] {
        &self.bytes
    }
}

impl From<[u8; 16]> for Klicensee {
    fn from(bytes: [u8; 16]) -> Self {
        Self { bytes }
    }
}
