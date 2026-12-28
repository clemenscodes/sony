use clap::Subcommand;
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use domain_driven_design_application::query::SynchronousQueryHandler;
use sony_application::catalog::derivation::Derivation;
use sony_application::catalog::{Catalog, CatalogError};
use sony_infrastructure_message_digest_sha1::MessageDigest;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Subcommand)]
pub(crate) enum NameArguments {
    #[command(
        name = "hash",
        about = "Prints the identifier a name yields, which needs no dictionary."
    )]
    Derivation {
        #[arg(value_name = "NAME", help = "The name of a function.")]
        name: String,
    },
}

impl Layer for NameArguments {
    type Layer = PresentationLayer;
}

impl NameArguments {
    pub(super) fn try_compose_report(
        &self,
        catalog: &Catalog<MessageDigest>,
    ) -> Result<String, CatalogError> {
        let Self::Derivation { name } = self;
        let derivation = Derivation::from(name.clone());
        let function = catalog.resolve_query(derivation)?;
        let name = function.name();
        let identifier = function.identifier();
        let report = format!("[SONY] {name} yields {identifier}.");
        Ok(report)
    }
}
