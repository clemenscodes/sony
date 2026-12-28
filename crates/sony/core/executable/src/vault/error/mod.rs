use domain_driven_design_application::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum VaultError {
    Keyset { revision: u16, program: u32 },
}

impl Layer for VaultError {
    type Layer = DomainLayer;
}
