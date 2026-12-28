use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum ContentIdentifierError {
    Letter { byte: u8 },
}

impl Layer for ContentIdentifierError {
    type Layer = DomainLayer;
}
