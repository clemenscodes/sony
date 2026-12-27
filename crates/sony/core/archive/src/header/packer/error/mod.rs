use bytes::Bytes;
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum PackerError {
    Packer { packer: Bytes<4> },
}

impl fmt::Display for PackerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Packer { packer } => {
                let packer_bytes = <[u8; 4]>::from(*packer);
                let text = String::from_utf8_lossy(&packer_bytes);
                write!(
                    formatter,
                    "[SONY] the archives this crate reads are packed with zlib and this one states {text}."
                )
            }
        }
    }
}

impl error::Error for PackerError {}
