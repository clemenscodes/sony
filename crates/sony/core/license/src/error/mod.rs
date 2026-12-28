use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum LicenseError {
    Length { byte_count: usize },
}

impl Layer for LicenseError {
    type Layer = DomainLayer;
}
