use crate::file::File;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use sony_core_package::Package;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Contents {
    package: Package,
    entry_count: usize,
}

impl Layer for Contents {
    type Layer = ApplicationLayer;
}

impl Contents {
    pub fn content_identifier(&self) -> String {
        self.package.content_identifier().to_string()
    }

    pub fn entry_count(&self) -> usize {
        self.entry_count
    }

    pub fn extract_files(&self) -> impl Iterator<Item = File> {
        self.package.extract_files().map(|file| {
            let path = file.path().letters().to_string();
            let bytes = Vec::from(file);
            File::from((path, bytes))
        })
    }
}

impl From<(Package, usize)> for Contents {
    fn from((package, entry_count): (Package, usize)) -> Self {
        Self {
            package,
            entry_count,
        }
    }
}
