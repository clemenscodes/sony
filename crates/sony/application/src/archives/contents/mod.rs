use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use sony_core_archive::Archive;
use sony_core_archive::manifest::Manifest;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Contents {
    archive: Archive,
    manifest: Manifest,
}

impl Layer for Contents {
    type Layer = ApplicationLayer;
}

impl Contents {
    pub fn file_count(&self) -> usize {
        self.manifest.count()
    }

    pub(crate) fn archive(&self) -> &Archive {
        &self.archive
    }

    pub(crate) fn manifest(&self) -> &Manifest {
        &self.manifest
    }
}

impl From<(Archive, Manifest)> for Contents {
    fn from((archive, manifest): (Archive, Manifest)) -> Self {
        Self { archive, manifest }
    }
}
