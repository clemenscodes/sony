mod error;

pub use error::CiphertextError;

use crate::header::Header;
use crate::metadata::Metadata;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_blob::Blob;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Ciphertext {
    header: Header,
    metadata: Metadata,
    package: Blob,
}

impl Layer for Ciphertext {
    type Layer = DomainLayer;
}

impl ValueObject for Ciphertext {}

impl Ciphertext {
    pub fn vector(&self) -> &[u8; Header::VECTOR] {
        self.header.vector()
    }

    pub fn metadata(&self) -> &Metadata {
        &self.metadata
    }

    pub fn bytes(&self) -> &[u8] {
        let offset = self.header.contents_offset();
        let contents_end = offset + self.header.contents_length();
        &self.package.bytes()[offset..contents_end]
    }

    pub(crate) fn header(&self) -> &Header {
        &self.header
    }
}

impl TryFrom<Blob> for Ciphertext {
    type Error = CiphertextError;

    fn try_from(package: Blob) -> Result<Self, Self::Error> {
        let header = Header::try_from(&package)?;
        let metadata = Metadata::try_from((&package, &header))?;
        package.try_read_chunk(header.contents_offset(), header.contents_length())?;
        Ok(Self {
            header,
            metadata,
            package,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::header::HeaderError;
    use crate::metadata::MetadataError;
    use alloc::vec::Vec;

    mod fixture {
        use super::*;

        pub(super) fn blob_factory() -> Blob {
            let header = Header::from((0, 3));
            let header_bytes = <[u8; Header::LENGTH]>::from(&header);
            let bytes = [header_bytes.as_slice(), &[1, 2, 3]].concat();
            Blob::from(bytes)
        }
    }

    #[test]
    fn a_ciphertext_is_the_contents_that_follow_the_header() {
        let blob = fixture::blob_factory().write_chunk(0x70, &[0x11; Header::VECTOR]);

        let ciphertext = Ciphertext::try_from(blob).unwrap();

        assert_eq!(ciphertext.bytes(), &[1, 2, 3]);
        assert_eq!(ciphertext.vector(), &[0x11; Header::VECTOR]);
        assert_eq!(ciphertext.metadata().entry_count(), 0);
    }

    #[test]
    fn a_package_that_ends_inside_its_contents_is_an_error() {
        let bytes = Vec::from(fixture::blob_factory());
        let blob = Blob::from(&bytes[..0x82]);

        let ciphertext = Ciphertext::try_from(blob);

        let byte_count: usize = 0x82;
        assert_eq!(
            ciphertext.unwrap_err(),
            CiphertextError::Length { byte_count }
        );
    }

    #[test]
    fn a_file_without_a_header_is_an_error() {
        let blob = Blob::from([0x7F].as_slice());

        let ciphertext = Ciphertext::try_from(blob);

        let header = HeaderError::Length { byte_count: 1 };
        assert_eq!(ciphertext.unwrap_err(), CiphertextError::Header { header });
    }

    #[test]
    fn metadata_past_the_end_is_an_error() {
        let blob = fixture::blob_factory()
            .write_chunk(0x0A, &[0x10])
            .write_chunk(0x0F, &[1]);

        let ciphertext = Ciphertext::try_from(blob);

        let metadata = MetadataError::Length { byte_count: 0x83 };
        let error = CiphertextError::Metadata { metadata };
        assert_eq!(ciphertext.unwrap_err(), error);
    }
}
