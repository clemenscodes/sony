pub mod adapters;
pub mod derivation;
pub mod klicensee;
pub mod verification;

use crate::licenses::adapters::LicenseAdapters;
use crate::licenses::derivation::Derivation;
use crate::licenses::klicensee::Klicensee;
use crate::licenses::verification::Verification;
use crate::licenses::verification::content::Content;
use crate::port::authentication_code::AuthenticationCode;
use crate::port::block_cipher::BlockCipher;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::{Query, SynchronousQueryHandler};
use sony_core_blob::Blob;
use sony_core_edata::Edata;
use sony_core_edata::header::Header;
use sony_core_license::License;
use sony_core_license::seed::Seed;

#[derive(Clone, Debug)]
pub struct Licenses<Adapters: LicenseAdapters> {
    block_cipher: Adapters::BlockCipher,
    authentication_code: Adapters::AuthenticationCode,
}

impl<Adapters: LicenseAdapters> Layer for Licenses<Adapters> {
    type Layer = ApplicationLayer;
}

impl<Adapters: LicenseAdapters> ApplicationService for Licenses<Adapters> {}

impl<Adapters: LicenseAdapters> From<(Adapters::BlockCipher, Adapters::AuthenticationCode)>
    for Licenses<Adapters>
{
    fn from(
        (block_cipher, authentication_code): (Adapters::BlockCipher, Adapters::AuthenticationCode),
    ) -> Self {
        Self {
            block_cipher,
            authentication_code,
        }
    }
}

impl<Adapters: LicenseAdapters> SynchronousQueryHandler<Derivation> for Licenses<Adapters> {
    fn resolve_query(&self, derivation: Derivation) -> <Derivation as Query>::Output {
        let blob = Blob::from(Vec::from(derivation));
        let license = License::try_from(&blob)?;
        let seed = self
            .block_cipher
            .decrypt_block(&License::KEY, license.bytes());
        let seed = Seed::from(seed);
        let klicensee = sony_core_license::klicensee::Klicensee::from(&seed);
        Ok(Klicensee::from(*klicensee.bytes()))
    }
}

impl<Adapters: LicenseAdapters> SynchronousQueryHandler<Verification> for Licenses<Adapters> {
    fn resolve_query(&self, verification: Verification) -> <Verification as Query>::Output {
        let blob = Blob::from(verification.edata());
        let header = Header::try_from(&blob)?;
        let klicensee = verification.klicensee();
        let key = self
            .block_cipher
            .decrypt_block(&Edata::KEY, klicensee.bytes());
        let message = header.message();
        let code = self.authentication_code.compute_code(&key, message);
        let authentication_code = sony_core_edata::code::AuthenticationCode::from(code);
        let edata = Edata::try_from((header, authentication_code))?;
        let content_identifier = edata.content_identifier().to_string();
        let block_length = edata.block_length();
        let length = edata.length();
        Ok(Content::from((content_identifier, block_length, length)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::licenses::adapters::tests::helper::Adapters;
    use crate::licenses::derivation::LicenseError;
    use crate::licenses::verification::EdataError;
    use crate::port::{authentication_code, block_cipher};

    mod fixture {
        use super::*;

        pub(super) fn licenses_factory() -> Licenses<Adapters> {
            let block_cipher = block_cipher::tests::helper::BlockCipher;
            let authentication_code = authentication_code::tests::helper::AuthenticationCode;
            Licenses::from((block_cipher, authentication_code))
        }

        pub(super) fn klicensee_factory() -> Klicensee {
            Klicensee::from([0x5A; 16])
        }

        pub(super) fn edata_factory() -> Vec<u8> {
            let licenses = licenses_factory();
            let klicensee = klicensee_factory();
            let blob = Blob::from(vec![0; 0x100])
                .write_chunk(0x00, b"NPD\0\0\0\0\x02\0\0\0\x02")
                .write_chunk(0x10, b"UP9000-TEST_")
                .write_chunk(0x80, &[0, 0, 0, 0x0C, 0, 0, 0x40, 0])
                .write_chunk(0x8E, &[0x12, 0x34]);
            let key = licenses
                .block_cipher
                .decrypt_block(&Edata::KEY, klicensee.bytes());
            let message = &blob.bytes()[..0xA0];
            let code = licenses.authentication_code.compute_code(&key, message);
            Vec::from(blob.write_chunk(0xA0, &code))
        }
    }

    #[test]
    fn a_license_yields_its_klicensee() {
        let licenses = fixture::licenses_factory();
        let derivation = Derivation::from(License::KEY.to_vec());

        let klicensee = licenses.resolve_query(derivation).unwrap();

        let seed = Seed::from([0; 16]);
        let expectation = sony_core_license::klicensee::Klicensee::from(&seed);
        assert_eq!(klicensee.bytes(), expectation.bytes());
    }

    #[test]
    fn a_license_of_another_length_is_an_error() {
        let licenses = fixture::licenses_factory();

        let klicensee = licenses.resolve_query(Derivation::from(vec![0; 17]));

        let byte_count: usize = 17;
        assert_eq!(klicensee.unwrap_err(), LicenseError::Length { byte_count });
    }

    #[test]
    fn a_klicensee_opens_its_protected_file() {
        let licenses = fixture::licenses_factory();
        let klicensee = fixture::klicensee_factory();
        let verification = Verification::from((fixture::edata_factory(), klicensee));

        let content = licenses.resolve_query(verification).unwrap();

        assert_eq!(content.identifier(), "UP9000-TEST_");
        assert_eq!(content.block_length(), 0x4000);
        assert_eq!(content.length(), 0x1234);
    }

    #[test]
    fn another_klicensee_is_an_error() {
        let licenses = fixture::licenses_factory();
        let klicensee = Klicensee::from([0; 16]);
        let verification = Verification::from((fixture::edata_factory(), klicensee));

        let content = licenses.resolve_query(verification);

        assert_eq!(content.unwrap_err(), EdataError::Klicensee);
    }

    #[test]
    fn a_file_of_another_format_is_an_error() {
        let licenses = fixture::licenses_factory();
        let klicensee = fixture::klicensee_factory();
        let verification = Verification::from((b"PSAR".to_vec(), klicensee));

        let content = licenses.resolve_query(verification);

        let byte_count: usize = 4;
        assert_eq!(content.unwrap_err(), EdataError::Length { byte_count });
    }
}
