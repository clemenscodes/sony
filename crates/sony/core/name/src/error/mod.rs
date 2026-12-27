use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NameError {
    Name { text: String },
}

impl fmt::Display for NameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Name { text } => {
                write!(formatter, "[SONY] {text} is no name.")
            }
        }
    }
}

impl error::Error for NameError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_that_yields_no_name_is_shown_as_it_is() {
        let text = String::from("cell Http");

        let error = NameError::Name { text };

        let error_text = error.to_string();
        assert_eq!(error_text, "[SONY] cell Http is no name.");
    }
}
