mod error;

pub use error::LicenseError;

use crate::header::Header;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_blob::Blob;
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum License {
    FreeLicense,
    Absence,
}

impl Layer for License {
    type Layer = DomainLayer;
}

impl ValueObject for License {}

impl License {
    pub const KEY: [u8; 16] = [
        0xF2, 0xFB, 0xCA, 0x7A, 0x75, 0xB0, 0x4E, 0xDC, 0x13, 0x90, 0x63, 0x8C, 0xCD, 0xFD, 0xD1,
        0xEE,
    ];

    const CONTROL: u32 = 3;
    const CONTROL_HEADER: usize = 16;
    const MAGIC: [u8; 4] = *b"NPD\0";
    const FREE_LICENSE: u32 = 3;
    const KLICENSEE: [u8; 16] = [
        0x72, 0xF9, 0x90, 0x78, 0x8F, 0x9C, 0xFF, 0x74, 0x57, 0x25, 0xF0, 0x8E, 0x4C, 0x12, 0x83,
        0x87,
    ];

    pub fn maybe_klicensee(&self) -> Option<&[u8; 16]> {
        match self {
            Self::Absence => None,
            Self::FreeLicense => Some(&Self::KLICENSEE),
        }
    }

    fn try_read_license(signed_blob: &Blob, offset: usize) -> Result<Self, LicenseError> {
        let magic: Field<4> = signed_blob.try_read_field(offset + 16)?;
        if magic.bytes() != &Self::MAGIC {
            let byte_count = signed_blob.length();
            return Err(LicenseError::Length { byte_count });
        }
        let license: Field<4> = signed_blob.try_read_field(offset + 24)?;
        let license = u32::from(license);
        if license != Self::FREE_LICENSE {
            return Err(LicenseError::License { license });
        }
        Ok(Self::FreeLicense)
    }
}

impl TryFrom<(&Blob, &Header)> for License {
    type Error = LicenseError;

    fn try_from((signed_blob, header): (&Blob, &Header)) -> Result<Self, Self::Error> {
        let mut offset = header.control_offset();
        let control_end = offset.saturating_add(header.control_length());
        while offset.saturating_add(Self::CONTROL_HEADER) <= control_end {
            let control: Field<8> = signed_blob.try_read_field(offset)?;
            let kind: Field<4> = Field::from(&control.bytes()[..4]);
            let length: Field<4> = Field::from(&control.bytes()[4..]);
            let length = usize::from(length);
            if length < Self::CONTROL_HEADER {
                let byte_count = signed_blob.length();
                return Err(LicenseError::Length { byte_count });
            }
            if u32::from(kind) == Self::CONTROL {
                return Self::try_read_license(signed_blob, offset);
            }
            offset += length;
        }
        Ok(Self::Absence)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elf::tests::fixture::signed_blob_factory;

    mod fixture {
        use super::*;

        pub(super) fn control_blob_factory() -> Blob {
            signed_blob_factory()
                .write_chunk(0x5E, &[0, 0x80])
                .write_chunk(0x67, &[0x40])
                .write_chunk(0x80, &[0, 0, 0, 1, 0, 0, 0, 0x10])
                .write_chunk(0x90, &[0, 0, 0, 3, 0, 0, 0, 0x30])
                .write_chunk(0xA0, b"NPD\0")
                .write_chunk(0xA8, &[0, 0, 0, 3])
        }
    }

    #[test]
    fn a_control_of_a_free_license_yields_the_klicensee_everybody_has() {
        let signed_blob = fixture::control_blob_factory();
        let header = Header::try_from(&signed_blob).unwrap();

        let license = License::try_from((&signed_blob, &header)).unwrap();

        assert_eq!(license, License::FreeLicense);
        assert_eq!(license.maybe_klicensee(), Some(&License::KLICENSEE));
    }

    #[test]
    fn a_file_without_a_control_has_no_license() {
        let signed_blob = signed_blob_factory();
        let header = Header::try_from(&signed_blob).unwrap();

        let license = License::try_from((&signed_blob, &header)).unwrap();

        assert_eq!(license, License::Absence);
        assert_eq!(license.maybe_klicensee(), None);
    }

    #[test]
    fn a_license_that_needs_a_key_of_its_own_is_an_error() {
        let signed_blob = fixture::control_blob_factory().write_chunk(0xAB, &[2]);
        let header = Header::try_from(&signed_blob).unwrap();

        let license = License::try_from((&signed_blob, &header));

        let error = LicenseError::License { license: 2 };
        assert_eq!(license.unwrap_err(), error);
    }

    #[test]
    fn a_control_of_a_license_with_another_magic_is_an_error() {
        let signed_blob = fixture::control_blob_factory().write_chunk(0xA0, b"PSAR");
        let header = Header::try_from(&signed_blob).unwrap();

        let license = License::try_from((&signed_blob, &header));

        let byte_count: usize = 0x400;
        assert_eq!(license.unwrap_err(), LicenseError::Length { byte_count });
    }

    #[test]
    fn a_control_shorter_than_its_header_is_an_error() {
        let signed_blob = fixture::control_blob_factory().write_chunk(0x87, &[8]);
        let header = Header::try_from(&signed_blob).unwrap();

        let license = License::try_from((&signed_blob, &header));

        let byte_count: usize = 0x400;
        assert_eq!(license.unwrap_err(), LicenseError::Length { byte_count });
    }

    #[test]
    fn a_control_past_the_end_of_the_file_is_an_error() {
        let bytes = fixture::control_blob_factory();
        let byte_counts = [0x80, 0x98, 0xA4];

        let outcomes = byte_counts.map(|byte_count| {
            let signed_blob = Blob::from(&bytes.bytes()[..byte_count]);
            let header = Header::try_from(&signed_blob).unwrap();
            License::try_from((&signed_blob, &header))
        });

        let errors = byte_counts.map(|byte_count| Err(LicenseError::Length { byte_count }));
        assert_eq!(outcomes, errors);
    }

    #[test]
    fn a_control_of_another_kind_alone_is_no_license() {
        let signed_blob = fixture::control_blob_factory().write_chunk(0x93, &[1]);
        let header = Header::try_from(&signed_blob).unwrap();

        let license = License::try_from((&signed_blob, &header)).unwrap();

        assert_eq!(license, License::Absence);
    }
}
