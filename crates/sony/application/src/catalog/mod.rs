use crate::derivation::Derivation;
use crate::error::CatalogError;
use crate::function::Function;
use crate::resolution::Resolution;
use domain_driven_design_core::application_service::ApplicationService;
use domain_driven_design_core::layer::{ApplicationLayer, Layer};
use domain_driven_design_core::query::{Query, SynchronousQueryHandler};
use sony_core_dictionary::Dictionary;
use sony_core_identifier::Identifier;
use sony_core_name::Name;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Catalog {
    dictionary: Dictionary,
}

impl Layer for Catalog {
    type Layer = ApplicationLayer;
}

impl ApplicationService for Catalog {}

impl From<Dictionary> for Catalog {
    fn from(dictionary: Dictionary) -> Self {
        Self { dictionary }
    }
}

impl TryFrom<()> for Catalog {
    type Error = CatalogError;

    fn try_from(_: ()) -> Result<Self, Self::Error> {
        Dictionary::try_from(())
            .map(Self::from)
            .map_err(CatalogError::from)
    }
}

impl SynchronousQueryHandler<Derivation> for Catalog {
    fn resolve_query(&self, derivation: Derivation) -> <Derivation as Query>::Output {
        let name = Name::try_from(derivation.name())?;
        Ok(Function::from(&name))
    }
}

impl SynchronousQueryHandler<Resolution> for Catalog {
    fn resolve_query(&self, resolution: Resolution) -> <Resolution as Query>::Output {
        let identifier = Identifier::try_from(resolution.identifier())?;
        let name = self.dictionary.try_resolve_name(&identifier)?;
        Ok(Function::from(name))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_yields_the_function_with_its_identifier() {
        let catalog = Catalog::try_from(()).unwrap();
        let derivation = Derivation::from(String::from("cellHttpUtilParseUri"));

        let function = catalog.resolve_query(derivation).unwrap();

        assert_eq!(function.identifier(), "32FAAF58");
    }

    #[test]
    fn a_text_with_a_blank_is_an_error_of_its_name() {
        let catalog = Catalog::try_from(()).unwrap();
        let derivation = Derivation::from(String::from("cell Http"));

        let error = catalog.resolve_query(derivation).unwrap_err();

        assert_eq!(error.to_string(), "[SONY] cell Http is no name.");
    }

    #[test]
    fn an_identifier_yields_the_function_with_its_name() {
        let catalog = Catalog::try_from(()).unwrap();
        let resolution = Resolution::from(String::from("9647570B"));

        let function = catalog.resolve_query(resolution).unwrap();

        assert_eq!(function.name(), "sendto");
    }

    #[test]
    fn a_text_in_lower_case_is_an_error_of_its_identifier() {
        let catalog = Catalog::try_from(()).unwrap();
        let resolution = Resolution::from(String::from("32faaf58"));

        let error = catalog.resolve_query(resolution).unwrap_err();

        assert_eq!(error.to_string(), "[SONY] 32faaf58 is no identifier.");
    }

    #[test]
    fn an_identifier_no_name_yields_is_an_error_of_the_dictionary() {
        let catalog = Catalog::try_from(()).unwrap();
        let resolution = Resolution::from(String::from("DEADBEEF"));

        let error = catalog.resolve_query(resolution).unwrap_err();

        assert_eq!(
            error.to_string(),
            "[SONY] no name of this dictionary yields DEADBEEF."
        );
    }
}
