use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum ChainKey {
    SixteenBytes { bytes: [u8; 16] },
    ThirtyTwoBytes { bytes: [u8; 32] },
}

impl Layer for ChainKey {
    type Layer = ApplicationLayer;
}

impl From<[u8; 16]> for ChainKey {
    fn from(bytes: [u8; 16]) -> Self {
        Self::SixteenBytes { bytes }
    }
}

impl From<[u8; 32]> for ChainKey {
    fn from(bytes: [u8; 32]) -> Self {
        Self::ThirtyTwoBytes { bytes }
    }
}
