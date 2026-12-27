mod application_layer;
mod domain_layer;
mod infrastructure_layer;
mod presentation_layer;
mod seal;

use crate::layer::seal::Seal;

pub use application_layer::ApplicationLayer;
pub use domain_layer::DomainLayer;
pub use infrastructure_layer::InfrastructureLayer;
pub use presentation_layer::PresentationLayer;

pub trait Layer {
    type Layer: Seal;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::fixture;

    #[test]
    fn a_domain_layer_type_names_the_domain_layer_as_its_layer() {
        let layer: DomainLayer = <fixture::DomainEvent as Layer>::Layer::default();

        let expectation = DomainLayer;
        assert_eq!(layer, expectation);
    }
}
