use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum RecordError {
    Kind { kind: u32 },
}

impl Layer for RecordError {
    type Layer = DomainLayer;
}
