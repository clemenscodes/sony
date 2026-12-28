use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum ExecutableError {
    Ceiling { length: usize },
}

impl Layer for ExecutableError {
    type Layer = DomainLayer;
}
