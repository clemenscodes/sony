use crate::record::RecordError;
use domain_driven_design_application::layer::{DomainLayer, Layer};
use domain_driven_design_application::value_object::ValueObject;
use sony_core_field::Field;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub(crate) enum Kind {
    Directory,
    File,
}

impl Layer for Kind {
    type Layer = DomainLayer;
}

impl ValueObject for Kind {}

impl Kind {
    const DIRECTORY: u8 = 4;
    const FILE: u8 = 3;
    const FILES: [u8; 4] = [1, 2, Kind::FILE, 9];
}

impl TryFrom<Field<4>> for Kind {
    type Error = RecordError;

    fn try_from(field: Field<4>) -> Result<Self, Self::Error> {
        let [_, _, _, letter] = *field.bytes();
        if letter == Self::DIRECTORY {
            return Ok(Self::Directory);
        }
        if Self::FILES.contains(&letter) {
            return Ok(Self::File);
        }
        let kind = u32::from(field);
        Err(RecordError::Kind { kind })
    }
}

impl From<Kind> for u8 {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Directory => Kind::DIRECTORY,
            Kind::File => Kind::FILE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_goes_out_to_its_byte_and_comes_back_the_same() {
        let kinds = [Kind::Directory, Kind::File];

        let bytes = kinds.map(u8::from);

        let kinds_copy = bytes.map(|byte| Kind::try_from(Field::from([byte].as_slice())));
        assert_eq!(kinds_copy, kinds.map(Ok));
    }

    #[test]
    fn a_kind_no_package_has_is_an_error() {
        let field = Field::from([0x80, 0, 0, 5].as_slice());

        let kind = Kind::try_from(field);

        let error = RecordError::Kind { kind: 0x80000005 };
        assert_eq!(kind.unwrap_err(), error);
    }

    #[test]
    fn every_kind_a_package_has_is_read_whatever_its_flags_are() {
        let letters = [1, 2, 3, 9, 4];

        let kinds = letters
            .map(|letter| Kind::try_from(Field::from([0x80, 0, 0, letter].as_slice())));

        let file = Ok(Kind::File);
        let expectations = [file, file, file, file, Ok(Kind::Directory)];
        assert_eq!(kinds, expectations);
    }
}
