use alloc::string::String;
use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum FilePathError {
    FilePath { letters: String },
    Letters,
}

impl Layer for FilePathError {
    type Layer = DomainLayer;
}
