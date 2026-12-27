use crate::signed_executable::header;
use crate::signed_executable::license;
use crate::signed_executable::metadata;
use crate::signed_executable::vault;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SignedExecutableError {
    Length { bytes: usize },
    Packing { bytes: usize },
    Header { header: header::HeaderError },
    License { license: license::LicenseError },
    Vault { vault: vault::VaultError },
    Metadata { metadata: metadata::MetadataError },
}

impl fmt::Display for SignedExecutableError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Length { bytes } => {
                write!(
                    formatter,
                    "[SONY] this file is {bytes} bytes and states it is longer."
                )
            }
            Self::Packing { bytes } => {
                write!(formatter, "[SONY] {bytes} packed bytes did not unpack.")
            }
            Self::Header { header } => fmt::Display::fmt(header, formatter),
            Self::License { license } => fmt::Display::fmt(license, formatter),
            Self::Vault { vault } => fmt::Display::fmt(vault, formatter),
            Self::Metadata { metadata } => fmt::Display::fmt(metadata, formatter),
        }
    }
}

impl error::Error for SignedExecutableError {}

impl From<header::HeaderError> for SignedExecutableError {
    fn from(header: header::HeaderError) -> Self {
        Self::Header { header }
    }
}

impl From<license::LicenseError> for SignedExecutableError {
    fn from(license: license::LicenseError) -> Self {
        Self::License { license }
    }
}

impl From<vault::VaultError> for SignedExecutableError {
    fn from(vault: vault::VaultError) -> Self {
        Self::Vault { vault }
    }
}

impl From<metadata::MetadataError> for SignedExecutableError {
    fn from(metadata: metadata::MetadataError) -> Self {
        Self::Metadata { metadata }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Integer;
    use bytes::blob::Blob;

    #[test]
    fn a_file_that_is_no_signed_executable_is_shown_as_the_header_states_it() {
        let magic = Blob::from(b"ELF\0".as_slice());
        let header = header::HeaderError::SignedExecutable { magic };

        let error = SignedExecutableError::Header { header };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] a signed executable begins with SCE and this one begins with ELF\0."
        );
    }

    #[test]
    fn a_license_this_repository_has_no_key_for_is_shown_as_the_license_states_it() {
        let license = Integer::from([0, 0, 0, 2]);
        let license = license::LicenseError::License { license };

        let error = SignedExecutableError::License { license };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] a license of 2 needs a key this repository does not have."
        );
    }

    #[test]
    fn a_revision_the_vault_has_no_keyset_for_is_shown_as_the_vault_states_it() {
        let revision = Integer::from([0, 7]);
        let program = Integer::from([0, 0, 0, 8]);
        let vault = vault::VaultError::Keyset { revision, program };

        let error = SignedExecutableError::Vault { vault };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] no keyset here fits revision 7 of program type 8."
        );
    }

    #[test]
    fn metadata_that_did_not_decrypt_is_shown_as_the_metadata_states_it() {
        let metadata = metadata::MetadataError::Metadata;

        let error = SignedExecutableError::Metadata { metadata };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] the metadata did not decrypt, so the keyset is the wrong one."
        );
    }

    #[test]
    fn a_file_that_ends_before_it_states_it_does_is_shown_with_how_many_bytes_it_has() {
        let bytes: usize = 128;

        let error = SignedExecutableError::Length { bytes };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] this file is 128 bytes and states it is longer."
        );
    }

    #[test]
    fn packed_bytes_that_did_not_unpack_are_shown_with_how_many_there_were() {
        let bytes: usize = 9;

        let error = SignedExecutableError::Packing { bytes };

        let error_text = error.to_string();
        assert_eq!(error_text, "[SONY] 9 packed bytes did not unpack.");
    }

    #[test]
    fn an_error_of_a_license_reaches_the_executable_it_was_read_for() {
        let license = Integer::from([0, 0, 0, 2]);
        let license = license::LicenseError::License { license };

        let error = SignedExecutableError::from(license);

        assert_eq!(error, SignedExecutableError::License { license });
    }

    #[test]
    fn an_error_of_the_vault_reaches_the_executable_it_was_read_for() {
        let revision = Integer::from([0, 7]);
        let program = Integer::from([0, 0, 0, 8]);
        let vault = vault::VaultError::Keyset { revision, program };

        let error = SignedExecutableError::from(vault);

        assert_eq!(error, SignedExecutableError::Vault { vault });
    }

    #[test]
    fn an_error_of_the_metadata_reaches_the_executable_it_was_read_for() {
        let metadata = metadata::MetadataError::Metadata;

        let error = SignedExecutableError::from(metadata);

        assert_eq!(error, SignedExecutableError::Metadata { metadata });
    }
}
