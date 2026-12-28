#![no_std]

mod error;

pub mod klicensee;
pub mod seed;

pub use error::LicenseError;

use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_blob::Blob;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct License {
    bytes: [u8; License::LENGTH],
}

impl Layer for License {
    type Layer = DomainLayer;
}

impl ValueObject for License {}

impl License {
    pub const LENGTH: usize = 16;
    pub const KEY: [u8; License::LENGTH] = [
        0x86, 0x9F, 0x77, 0x45, 0xC1, 0x3F, 0xD8, 0x90, 0xCC, 0xF2, 0x91, 0x88, 0xE3, 0xCC, 0x3E,
        0xDF,
    ];

    pub fn bytes(&self) -> &[u8; Self::LENGTH] {
        &self.bytes
    }
}

impl TryFrom<&Blob> for License {
    type Error = LicenseError;

    fn try_from(license: &Blob) -> Result<Self, Self::Error> {
        let byte_count = license.length();
        <[u8; Self::LENGTH]>::try_from(license.bytes())
            .map(|bytes| Self { bytes })
            .or(Err(LicenseError::Length { byte_count }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_license_is_the_sixteen_bytes_of_its_file() {
        let blob = Blob::from([0xCC; License::LENGTH].as_slice());

        let license = License::try_from(&blob).unwrap();

        assert_eq!(license.bytes(), &[0xCC; License::LENGTH]);
    }

    #[test]
    fn a_file_of_another_length_is_an_error() {
        let blob = Blob::from([0; 17].as_slice());

        let license = License::try_from(&blob);

        let byte_count: usize = 17;
        assert_eq!(license.unwrap_err(), LicenseError::Length { byte_count });
    }
}
