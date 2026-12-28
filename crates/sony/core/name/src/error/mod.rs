use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NameError {
    Name { text: String },
}

impl Layer for NameError {
    type Layer = DomainLayer;
}
