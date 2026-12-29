mod error;

pub mod keyset;

pub use error::VaultError;

use crate::header::Header;
use crate::vault::keyset::Keyset;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Vault {
    keysets: [Keyset; Vault::KEYSETS],
}

impl Layer for Vault {
    type Layer = DomainLayer;
}

impl ValueObject for Vault {}

impl Vault {
    const KEYSETS: usize = 5;
    const NPDRM: u32 = 8;
    const APPLICATION: u32 = 4;
    const KEY_REVISION: u16 = 1;
    const FOURTH_KEY_REVISION: u16 = 0x04;
    const TWENTY_EIGHTH_KEY_REVISION: u16 = 0x1C;

    pub fn try_select_keyset(&self, header: &Header) -> Result<&Keyset, VaultError> {
        let revision = header.revision();
        let program = header.program();
        for keyset in &self.keysets {
            if keyset.revision() == revision && keyset.program() == program {
                return Ok(keyset);
            }
        }
        Err(VaultError::Keyset { revision, program })
    }
}

impl From<()> for Vault {
    fn from(_: ()) -> Self {
        let key = [
            0xF9, 0xED, 0xD0, 0x30, 0x1F, 0x77, 0x0F, 0xAB, 0xBA, 0x88, 0x63, 0xD9, 0x89, 0x7F,
            0x0F, 0xEA, 0x65, 0x51, 0xB0, 0x94, 0x31, 0xF6, 0x13, 0x12, 0x65, 0x4E, 0x28, 0xF4,
            0x35, 0x33, 0xEA, 0x6B,
        ];
        let vector = [
            0xA5, 0x51, 0xCC, 0xB4, 0xA4, 0x2C, 0x37, 0xA7, 0x34, 0xA2, 0xB4, 0xF9, 0x65, 0x7D,
            0x55, 0x40,
        ];
        let npdrm = Keyset::from((Self::KEY_REVISION, Self::NPDRM, key, vector));
        let key = [
            0x79, 0x48, 0x18, 0x39, 0xC4, 0x06, 0xA6, 0x32, 0xBD, 0xB4, 0xAC, 0x09, 0x3D, 0x73,
            0xD9, 0x9A, 0xE1, 0x58, 0x7F, 0x24, 0xCE, 0x7E, 0x69, 0x19, 0x2C, 0x1C, 0xD0, 0x01,
            0x02, 0x74, 0xA8, 0xAB,
        ];
        let vector = [
            0x6F, 0x0F, 0x25, 0xE1, 0xC8, 0xC4, 0xB7, 0xAE, 0x70, 0xDF, 0x96, 0x8B, 0x04, 0x52,
            0x1D, 0xDA,
        ];
        let application = Keyset::from((Self::KEY_REVISION, Self::APPLICATION, key, vector));
        let key = [
            0x81, 0x03, 0xEA, 0x9D, 0xB7, 0x90, 0x57, 0x82, 0x19, 0xC4, 0xCE, 0xDF, 0x05, 0x92,
            0xB4, 0x30, 0x64, 0xA7, 0xD9, 0x8B, 0x60, 0x1B, 0x6C, 0x7B, 0xC4, 0x51, 0x08, 0xC4,
            0x04, 0x7A, 0xA8, 0x0F,
        ];
        let vector = [
            0x24, 0x6F, 0x4B, 0x83, 0x28, 0xBE, 0x6A, 0x2D, 0x39, 0x4E, 0xDE, 0x20, 0x47, 0x92,
            0x47, 0xC5,
        ];
        let twenty_eighth_npdrm = Keyset::from((
            Self::TWENTY_EIGHTH_KEY_REVISION,
            Self::NPDRM,
            key,
            vector,
        ));
        let key = [
            0x83, 0x8F, 0x58, 0x60, 0xCF, 0x97, 0xCD, 0xAD, 0x75, 0xB3, 0x99, 0xCA, 0x44, 0xF4,
            0xC2, 0x14, 0xCD, 0xF9, 0x51, 0xAC, 0x79, 0x52, 0x98, 0xD7, 0x1D, 0xF3, 0xC3, 0xB7,
            0xE9, 0x3A, 0xAE, 0xDA,
        ];
        let vector = [
            0x7F, 0xDB, 0xB2, 0xE9, 0x24, 0xD1, 0x82, 0xBB, 0x0D, 0x69, 0x84, 0x4A, 0xDC, 0x4E,
            0xCA, 0x5B,
        ];
        let fourth_application = Keyset::from((
            Self::FOURTH_KEY_REVISION,
            Self::APPLICATION,
            key,
            vector,
        ));
        let key = [
            0xCF, 0xF0, 0x25, 0x37, 0x5B, 0xA0, 0x07, 0x92, 0x26, 0xBE, 0x01, 0xF4, 0xA3, 0x1F,
            0x34, 0x6D, 0x79, 0xF6, 0x2C, 0xFB, 0x64, 0x3C, 0xA9, 0x10, 0xE1, 0x6C, 0xF6, 0x0B,
            0xD9, 0x09, 0x27, 0x52,
        ];
        let vector = [
            0xFD, 0x40, 0x66, 0x4E, 0x2E, 0xBB, 0xA0, 0x1B, 0xF3, 0x59, 0xB0, 0xDC, 0xDF, 0x54,
            0x3D, 0xA4,
        ];
        let twenty_eighth_application = Keyset::from((
            Self::TWENTY_EIGHTH_KEY_REVISION,
            Self::APPLICATION,
            key,
            vector,
        ));
        let keysets = [
            npdrm,
            application,
            twenty_eighth_npdrm,
            fourth_application,
            twenty_eighth_application,
        ];
        Self { keysets }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elf::tests::fixture::signed_blob_factory;

    #[test]
    fn a_keyset_fits_the_revision_and_the_program_of_a_header() {
        let vault = Vault::from(());
        let signed_blob = signed_blob_factory().write_chunk(0x09, &[0x1C]);
        let header = Header::try_from(&signed_blob).unwrap();

        let keyset = vault.try_select_keyset(&header).unwrap();

        assert_eq!(keyset.key()[..4], [0x81, 0x03, 0xEA, 0x9D]);
        assert_eq!(keyset.vector()[..4], [0x24, 0x6F, 0x4B, 0x83]);
    }

    #[test]
    fn a_revision_without_a_keyset_is_an_error() {
        let vault = Vault::from(());
        let signed_blob = signed_blob_factory().write_chunk(0x09, &[0x19]);
        let header = Header::try_from(&signed_blob).unwrap();

        let keyset = vault.try_select_keyset(&header);

        let error = VaultError::Keyset {
            revision: 0x19,
            program: 8,
        };
        assert_eq!(keyset.unwrap_err(), error);
    }

    #[test]
    fn every_keyset_fits_one_revision_and_one_program() {
        let vault = Vault::from(());
        let fields = [(0x01, 8), (0x01, 4), (0x1C, 8), (0x04, 4), (0x1C, 4)];

        let keys = fields.map(|(revision, program)| {
            let signed_blob = signed_blob_factory()
                .write_chunk(0x09, &[revision])
                .write_chunk(0x7F, &[program]);
            let header = Header::try_from(&signed_blob).unwrap();
            let keyset = vault.try_select_keyset(&header).unwrap();
            [
                keyset.key()[0],
                keyset.key()[31],
                keyset.vector()[0],
                keyset.vector()[15],
            ]
        });

        let expectations = [
            [0xF9, 0x6B, 0xA5, 0x40],
            [0x79, 0xAB, 0x6F, 0xDA],
            [0x81, 0x0F, 0x24, 0xC5],
            [0x83, 0xDA, 0x7F, 0x5B],
            [0xCF, 0x52, 0xFD, 0xA4],
        ];
        assert_eq!(keys, expectations);
    }
}
