use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum BlockError {
    Packing { bytes: usize },
}

impl fmt::Display for BlockError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Packing { bytes } => {
                write!(formatter, "[SONY] {bytes} packed bytes did not unpack.")
            }
        }
    }
}

impl error::Error for BlockError {}
