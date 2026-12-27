use crate::header::packer;
use crate::header::version;
use bytes::blob::Blob;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HeaderError {
    Archive { magic: Blob },
    Length { bytes: usize },
    Packer { packer: packer::PackerError },
    Version { version: version::VersionError },
}

impl fmt::Display for HeaderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Archive { magic } => {
                let magic = Vec::<u8>::from(magic);
                let text = String::from_utf8_lossy(&magic);
                write!(
                    formatter,
                    "[SONY] an archive begins with PSAR and this one begins with {text}."
                )
            }
            Self::Length { bytes } => {
                write!(
                    formatter,
                    "[SONY] this file is {bytes} bytes and states it is longer."
                )
            }
            Self::Packer { packer } => fmt::Display::fmt(packer, formatter),
            Self::Version { version } => fmt::Display::fmt(version, formatter),
        }
    }
}

impl error::Error for HeaderError {}

impl From<packer::PackerError> for HeaderError {
    fn from(packer: packer::PackerError) -> Self {
        Self::Packer { packer }
    }
}

impl From<version::VersionError> for HeaderError {
    fn from(version: version::VersionError) -> Self {
        Self::Version { version }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Bytes;
    use bytes::Integer;

    #[test]
    fn a_packer_this_crate_cannot_unpack_is_shown_as_the_packer_states_it() {
        let packer = Bytes::from(*b"lzma");
        let packer = packer::PackerError::Packer { packer };

        let error = HeaderError::Packer { packer };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] the archives this crate reads are packed with zlib and this one states lzma."
        );
    }

    #[test]
    fn a_version_this_repository_has_never_read_is_shown_as_the_version_states_it() {
        let major_version = Integer::from([0, 1]);
        let minor_version = Integer::from([0, 5]);
        let version = version::VersionError::ArchiveVersion {
            major_version,
            minor_version,
        };

        let error = HeaderError::Version { version };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] this repository has read the archive versions 1.3 and 1.4 and this one states 1.5."
        );
    }

    #[test]
    fn a_file_that_ends_before_the_header_does_is_shown_with_how_many_bytes_it_has() {
        let bytes: usize = 12;

        let error = HeaderError::Length { bytes };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] this file is 12 bytes and states it is longer."
        );
    }

    #[test]
    fn an_error_of_a_packer_reaches_the_header_it_was_read_for() {
        let packer = Bytes::from(*b"lzma");
        let packer = packer::PackerError::Packer { packer };

        let error = HeaderError::from(packer);

        assert_eq!(error, HeaderError::Packer { packer });
    }

    #[test]
    fn an_error_of_a_version_reaches_the_header_it_was_read_for() {
        let major_version = Integer::from([0, 1]);
        let minor_version = Integer::from([0, 5]);
        let version = version::VersionError::ArchiveVersion {
            major_version,
            minor_version,
        };

        let error = HeaderError::from(version);

        assert_eq!(error, HeaderError::Version { version });
    }
}
