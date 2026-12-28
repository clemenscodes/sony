use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum MetadataError {
    Length { byte_count: usize },
    Metadata { offset: usize, ceiling: usize },
    Entry { byte_count: usize },
}

impl Layer for MetadataError {
    type Layer = DomainLayer;
}
