mod error;

pub mod derivation;
pub mod function;
pub mod resolution;

pub use error::CatalogError;

use crate::catalog::derivation::Derivation;
use crate::catalog::function::Function;
use crate::catalog::resolution::Resolution;
use crate::port::message_digest::MessageDigest;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::{Query, SynchronousQueryHandler};
use sony_core_dictionary::Dictionary;
use sony_core_dictionary::entry::Entry;
use sony_core_dictionary::names::Names;
use sony_core_identifier::Identifier;
use sony_core_identifier::digest::Digest;
use sony_core_identifier::message::Message;
use sony_core_name::Name;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Catalog<MessageDigestType> {
    message_digest: MessageDigestType,
}

impl<MessageDigestType> Layer for Catalog<MessageDigestType> {
    type Layer = ApplicationLayer;
}

impl<MessageDigestType> ApplicationService for Catalog<MessageDigestType> {}

impl<MessageDigestType: MessageDigest> Catalog<MessageDigestType> {
    fn derive_identifier(&self, name: &Name) -> Identifier {
        let message = Message::from(name);
        let digest = self.message_digest.compute_digest(message.bytes());
        let digest = Digest::from(digest);
        Identifier::from(&digest)
    }

    fn try_compose_dictionary(&self, names: Names) -> Result<Dictionary, CatalogError> {
        let mut entries = Vec::new();
        for name in names {
            let identifier = self.derive_identifier(&name);
            let entry = Entry::from((name, identifier));
            entries.push(entry);
        }
        Dictionary::try_from(entries).map_err(CatalogError::from)
    }
}

impl<MessageDigestType: MessageDigest> From<MessageDigestType> for Catalog<MessageDigestType> {
    fn from(message_digest: MessageDigestType) -> Self {
        Self { message_digest }
    }
}

impl<MessageDigestType: MessageDigest> SynchronousQueryHandler<Derivation>
    for Catalog<MessageDigestType>
{
    fn resolve_query(&self, derivation: Derivation) -> <Derivation as Query>::Output {
        let name = Name::try_from(derivation.name())?;
        let identifier = self.derive_identifier(&name);
        Ok(Function::from((&name, &identifier)))
    }
}

impl<MessageDigestType: MessageDigest> SynchronousQueryHandler<Resolution>
    for Catalog<MessageDigestType>
{
    fn resolve_query(&self, resolution: Resolution) -> <Resolution as Query>::Output {
        let identifier = Identifier::try_from(resolution.identifier())?;
        let names = Names::try_from(()).map_err(CatalogError::from);
        let dictionary = names.and_then(|names| self.try_compose_dictionary(names))?;
        let name = dictionary.try_resolve_name(&identifier)?;
        Ok(Function::from((name, &identifier)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::port::message_digest;

    mod fixture {
        use super::*;

        pub(super) fn catalog_factory() -> Catalog<message_digest::tests::helper::MessageDigest> {
            let message_digest = message_digest::tests::helper::MessageDigest::from(16777619);
            Catalog::from(message_digest)
        }
    }

    #[test]
    fn the_identifier_a_name_yields_resolves_to_the_name() {
        let catalog = fixture::catalog_factory();
        let derivation = Derivation::from(String::from("sendto"));
        let function = catalog.resolve_query(derivation).unwrap();
        let identifier = function.identifier().to_string();

        let resolution = catalog.resolve_query(Resolution::from(identifier));

        assert_eq!(function.name(), "sendto");
        assert_eq!(resolution, Ok(function));
    }

    #[test]
    fn a_digest_all_names_share_is_an_error() {
        let message_digest = message_digest::tests::helper::MessageDigest::from(0);
        let catalog = Catalog::from(message_digest);
        let resolution = Resolution::from(String::from("9647570B"));

        let function = catalog.resolve_query(resolution);

        assert!(function.is_err());
    }

    #[test]
    fn a_text_with_a_blank_is_an_error_of_its_name() {
        let catalog = fixture::catalog_factory();
        let derivation = Derivation::from(String::from("cell Http"));

        let function = catalog.resolve_query(derivation);

        let text = String::from("cell Http");
        assert_eq!(function.unwrap_err(), CatalogError::Name { text });
    }

    #[test]
    fn a_text_in_lower_case_is_an_error_of_its_identifier() {
        let catalog = fixture::catalog_factory();
        let resolution = Resolution::from(String::from("32faaf58"));

        let function = catalog.resolve_query(resolution);

        let text = String::from("32faaf58");
        assert_eq!(function.unwrap_err(), CatalogError::Identifier { text });
    }

    #[test]
    fn an_identifier_no_name_yields_is_an_error_of_the_dictionary() {
        let catalog = fixture::catalog_factory();
        let resolution = Resolution::from(String::from("DEADBEEF"));

        let function = catalog.resolve_query(resolution);

        let identifier = String::from("DEADBEEF");
        assert_eq!(function.unwrap_err(), CatalogError::Absence { identifier });
    }
}
