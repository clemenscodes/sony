use crate::header::version::Version;
use bytes::Integer;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum VersionError {
    ArchiveVersion {
        major_version: Integer<{ Version::FIELD_LENGTH }>,
        minor_version: Integer<{ Version::FIELD_LENGTH }>,
    },
}

impl fmt::Display for VersionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ArchiveVersion {
                major_version,
                minor_version,
            } => {
                let major_version = u16::from(*major_version);
                let minor_version = u16::from(*minor_version);
                write!(
                    formatter,
                    "[SONY] this repository has read the archive versions 1.3 and 1.4 and this one states {major_version}.{minor_version}."
                )
            }
        }
    }
}

impl error::Error for VersionError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_archive_version_is_shown_the_way_this_repository_writes_the_ones_it_reads() {
        let major_version = Integer::from([0, 1]);
        let minor_version = Integer::from([0, 5]);

        let error = VersionError::ArchiveVersion {
            major_version,
            minor_version,
        };

        let error_text = error.to_string();
        assert_eq!(
            error_text,
            "[SONY] this repository has read the archive versions 1.3 and 1.4 and this one states 1.5."
        );
    }
}
