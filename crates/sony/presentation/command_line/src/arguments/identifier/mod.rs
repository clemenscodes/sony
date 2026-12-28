use clap::Subcommand;
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use domain_driven_design_application::query::SynchronousQueryHandler;
use sony_application::catalog::resolution::Resolution;
use sony_application::catalog::{Catalog, CatalogError};
use sony_infrastructure_message_digest_sha1::MessageDigest;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Subcommand)]
pub(crate) enum IdentifierArguments {
    #[command(
        name = "resolve",
        about = "Prints the name of an identifier, where the dictionary contains that name."
    )]
    Resolution {
        #[arg(
            value_name = "IDENTIFIER",
            help = "The identifier in a module table, eight hexadecimal digits in upper case."
        )]
        identifier: String,
    },
}

impl Layer for IdentifierArguments {
    type Layer = PresentationLayer;
}

impl IdentifierArguments {
    pub(super) fn try_compose_report(
        &self,
        catalog: &Catalog<MessageDigest>,
    ) -> Result<String, CatalogError> {
        let Self::Resolution { identifier } = self;
        let resolution = Resolution::from(identifier.clone());
        let function = catalog.resolve_query(resolution)?;
        let name = function.name();
        let identifier = function.identifier();
        let report = format!("[SONY] {identifier} is the identifier of {name}.");
        Ok(report)
    }
}
