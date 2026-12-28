use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum CompressionError {
    Packing { byte_count: usize },
}

impl Layer for CompressionError {
    type Layer = ApplicationLayer;
}

impl fmt::Display for CompressionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::Packing { byte_count } = self;
        write!(
            formatter,
            "[SONY] {byte_count} packed bytes did not unpack."
        )
    }
}

impl error::Error for CompressionError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_states_how_many_bytes_did_not_unpack() {
        let error = CompressionError::Packing { byte_count: 6 };

        let text = error.to_string();

        assert_eq!(text, "[SONY] 6 packed bytes did not unpack.");
    }
}
