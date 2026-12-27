use crate::header::platform;
use crate::header::release;
use bytes::Bytes;
use sony_core_content_identifier::ContentIdentifierError;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum HeaderError {
    Magic {
        magic: Bytes<4>,
    },
    Length {
        bytes: usize,
    },
    Release {
        release: release::ReleaseError,
    },
    Platform {
        platform: platform::PlatformError,
    },
    ContentIdentifier {
        content_identifier: ContentIdentifierError,
    },
}

impl fmt::Display for HeaderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Magic { magic } => {
                write!(
                    formatter,
                    "[SONY] a package begins with 7F504B47 and this one begins with {magic}."
                )
            }
            Self::Length { bytes } => {
                write!(
                    formatter,
                    "[SONY] this file is {bytes} bytes and states it is longer."
                )
            }
            Self::Release { release } => fmt::Display::fmt(release, formatter),
            Self::Platform { platform } => fmt::Display::fmt(platform, formatter),
            Self::ContentIdentifier { content_identifier } => {
                fmt::Display::fmt(content_identifier, formatter)
            }
        }
    }
}

impl error::Error for HeaderError {}

impl From<release::ReleaseError> for HeaderError {
    fn from(release: release::ReleaseError) -> Self {
        Self::Release { release }
    }
}

impl From<platform::PlatformError> for HeaderError {
    fn from(platform: platform::PlatformError) -> Self {
        Self::Platform { platform }
    }
}

impl From<ContentIdentifierError> for HeaderError {
    fn from(content_identifier: ContentIdentifierError) -> Self {
        Self::ContentIdentifier { content_identifier }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bytes::Integer;
    use bytes::byte::Byte;

    #[test]
    fn a_file_that_begins_with_other_bytes_is_shown_as_the_four_it_begins_with() {
        let magic = Bytes::from([0x50, 0x53, 0x41, 0x52]);

        let error = HeaderError::Magic { magic };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] a package begins with 7F504B47 and this one begins with 50534152."
        );
    }

    #[test]
    fn a_file_that_ends_before_the_header_is_shown_as_the_bytes_it_has() {
        let bytes: usize = 12;

        let error = HeaderError::Length { bytes };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] this file is 12 bytes and states it is longer."
        );
    }

    #[test]
    fn a_release_the_store_never_served_is_shown_as_the_release_states_it() {
        let release = Integer::from([0x00, 0x00]);
        let release = release::ReleaseError::Release { release };

        let error = HeaderError::from(release);

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] every package this repository reads came from the store and this one states 0."
        );
    }

    #[test]
    fn a_platform_this_repository_has_no_package_of_is_shown_as_the_platform_states_it() {
        let platform = Integer::from([0x00, 0x02]);
        let platform = platform::PlatformError::Platform { platform };

        let error = HeaderError::from(platform);

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] this repository reads the packages of one console and this one states 2."
        );
    }

    #[test]
    fn a_content_identifier_that_is_no_letters_is_shown_as_the_content_identifier_states_it() {
        let byte = Byte::from(0xFF);
        let content_identifier = ContentIdentifierError::Letter { byte };

        let error = HeaderError::from(content_identifier);

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] a content identifier is letters and zeroes, and the byte FF is neither."
        );
    }
}
