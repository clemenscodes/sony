use crate::port::compression::Compression;
use crate::port::path_digest::PathDigest;

pub trait ArchiveAdapters {
    type PathDigest: PathDigest;
    type Compression: Compression;
}

#[cfg(test)]
pub(crate) mod tests {
    pub(crate) mod helper {
        use crate::archives::adapters::ArchiveAdapters;
        use crate::port::{compression, path_digest};
        use domain_driven_design_application::layer::{ApplicationLayer, Layer};

        #[derive(Clone, Debug)]
        pub(crate) struct Adapters;

        impl Layer for Adapters {
            type Layer = ApplicationLayer;
        }

        impl ArchiveAdapters for Adapters {
            type PathDigest = path_digest::tests::helper::PathDigest;
            type Compression = compression::tests::helper::Compression;
        }
    }
}
