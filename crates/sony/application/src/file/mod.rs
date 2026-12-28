use domain_driven_design_application::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct File {
    path: String,
    bytes: Vec<u8>,
}

impl Layer for File {
    type Layer = ApplicationLayer;
}

impl File {
    pub fn path(&self) -> &str {
        &self.path
    }

    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl From<(String, Vec<u8>)> for File {
    fn from((path, bytes): (String, Vec<u8>)) -> Self {
        Self { path, bytes }
    }
}

impl From<File> for Vec<u8> {
    fn from(file: File) -> Self {
        file.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_has_a_path_and_yields_its_bytes() {
        let file = File::from((String::from("one.pak"), vec![1, 2]));

        let path = file.path().to_string();

        assert_eq!(path, "one.pak");
        assert_eq!(file.bytes(), &[1, 2]);
        assert_eq!(Vec::from(file), vec![1, 2]);
    }
}
