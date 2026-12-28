use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum LicenseError {
    Length { byte_count: usize },
}

impl Layer for LicenseError {
    type Layer = ApplicationLayer;
}

impl From<sony_core_license::LicenseError> for LicenseError {
    fn from(error: sony_core_license::LicenseError) -> Self {
        let sony_core_license::LicenseError::Length { byte_count } = error;
        Self::Length { byte_count }
    }
}

impl fmt::Display for LicenseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self::Length { byte_count } = self;
        write!(
            formatter,
            "[SONY] a license is sixteen bytes and this file is {byte_count}."
        )
    }
}

impl error::Error for LicenseError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_error_states_the_length_of_the_file() {
        let error = sony_core_license::LicenseError::Length { byte_count: 17 };

        let text = LicenseError::from(error).to_string();

        assert_eq!(
            text,
            "[SONY] a license is sixteen bytes and this file is 17."
        );
    }
}
