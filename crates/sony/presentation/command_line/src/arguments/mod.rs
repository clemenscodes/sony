mod identifier;
mod name;

use clap::Parser;
use domain_driven_design_application::layer::{Layer, PresentationLayer};
use identifier::IdentifierArguments;
use name::NameArguments;
use sony_application::catalog::{Catalog, CatalogError};
use sony_infrastructure_message_digest_sha1::MessageDigest;
use std::io::{self, Write};
use std::process::ExitCode;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Parser)]
#[command(
    name = "sony",
    about = "Derives the identifier of a function from its name and resolves it back to the name."
)]
pub(crate) enum SonyArguments {
    #[command(about = "The name of a function.")]
    Name {
        #[command(subcommand)]
        name: NameArguments,
    },
    #[command(about = "The identifier of a function in a module table.")]
    Identifier {
        #[command(subcommand)]
        identifier: IdentifierArguments,
    },
}

impl Layer for SonyArguments {
    type Layer = PresentationLayer;
}

impl SonyArguments {
    fn try_compose_report(&self, catalog: &Catalog<MessageDigest>) -> Result<String, CatalogError> {
        match self {
            Self::Name { name } => name.try_compose_report(catalog),
            Self::Identifier { identifier } => identifier.try_compose_report(catalog),
        }
    }

    pub(crate) fn try_respond_exit_code<Report: Write, Errors: Write>(
        &self,
        mut report: Report,
        mut errors: Errors,
    ) -> io::Result<ExitCode> {
        let message_digest = MessageDigest::from(());
        let catalog = Catalog::from(message_digest);
        let response = self.try_compose_report(&catalog);
        match response {
            Ok(text) => writeln!(report, "{text}").map(|()| ExitCode::SUCCESS),
            Err(error) => writeln!(errors, "{error}").map(|()| ExitCode::FAILURE),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_without_a_concept_are_an_error() {
        let arguments = SonyArguments::try_parse_from(["sony"]);

        assert!(arguments.is_err());
    }

    #[test]
    fn a_name_without_an_action_is_an_error() {
        let arguments = SonyArguments::try_parse_from(["sony", "name"]);

        assert!(arguments.is_err());
    }

    #[test]
    fn the_identifier_of_a_name_goes_to_the_report() {
        let texts = ["sony", "name", "hash", "cellHttpUtilParseUri"];
        let arguments = SonyArguments::try_parse_from(texts).unwrap();
        let mut report = Vec::new();
        let mut errors = Vec::new();

        let exit_code = arguments
            .try_respond_exit_code(&mut report, &mut errors)
            .unwrap();

        assert_eq!(exit_code, ExitCode::SUCCESS);
        assert_eq!(report, b"[SONY] cellHttpUtilParseUri yields 32FAAF58.\n");
        assert!(errors.is_empty());
    }

    #[test]
    fn the_name_of_an_identifier_goes_to_the_report() {
        let texts = ["sony", "identifier", "resolve", "9647570B"];
        let arguments = SonyArguments::try_parse_from(texts).unwrap();
        let mut report = Vec::new();
        let mut errors = Vec::new();

        let exit_code = arguments
            .try_respond_exit_code(&mut report, &mut errors)
            .unwrap();

        assert_eq!(exit_code, ExitCode::SUCCESS);
        assert_eq!(report, b"[SONY] 9647570B is the identifier of sendto.\n");
        assert!(errors.is_empty());
    }

    #[test]
    fn an_identifier_no_name_yields_goes_to_the_errors() {
        let texts = ["sony", "identifier", "resolve", "DEADBEEF"];
        let arguments = SonyArguments::try_parse_from(texts).unwrap();
        let mut report = Vec::new();
        let mut errors = Vec::new();

        let exit_code = arguments
            .try_respond_exit_code(&mut report, &mut errors)
            .unwrap();

        assert_eq!(exit_code, ExitCode::FAILURE);
        assert!(report.is_empty());
        assert_eq!(
            errors,
            b"[SONY] no name of this dictionary yields DEADBEEF.\n"
        );
    }

    #[test]
    fn a_text_that_is_no_name_goes_to_the_errors() {
        let texts = ["sony", "name", "hash", "cell Http"];
        let arguments = SonyArguments::try_parse_from(texts).unwrap();
        let mut report = Vec::new();
        let mut errors = Vec::new();

        let exit_code = arguments
            .try_respond_exit_code(&mut report, &mut errors)
            .unwrap();

        assert_eq!(exit_code, ExitCode::FAILURE);
        assert!(report.is_empty());
        assert_eq!(errors, b"[SONY] cell Http is no name.\n");
    }

    #[test]
    fn the_identifier_of_another_name_goes_to_the_report() {
        let texts = ["sony", "name", "hash", "cellHttpUtilBase64Encoder"];
        let arguments = SonyArguments::try_parse_from(texts).unwrap();
        let mut report = Vec::new();
        let mut errors = Vec::new();

        let exit_code = arguments
            .try_respond_exit_code(&mut report, &mut errors)
            .unwrap();

        assert_eq!(exit_code, ExitCode::SUCCESS);
        assert_eq!(
            report,
            b"[SONY] cellHttpUtilBase64Encoder yields 83FAA354.\n"
        );
        assert!(errors.is_empty());
    }
}
