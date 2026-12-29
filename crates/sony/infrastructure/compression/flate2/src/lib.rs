use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use flate2::read::ZlibDecoder;
use flate2::write::ZlibEncoder;
use sony_application::port::compression;
use sony_application::port::compression::CompressionError;
use std::io::{self, Read, Write};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Compression;

impl Layer for Compression {
    type Layer = InfrastructureLayer;
}

impl Adapter for Compression {}

impl Port for Compression {}

impl DrivenPort for Compression {}

impl From<()> for Compression {
    fn from(_: ()) -> Self {
        Self
    }
}

impl Compression {
    const EFFORT: u32 = 9;
}

impl compression::Compression for Compression {
    fn pack_bytes(&self, bytes: &[u8]) -> Vec<u8> {
        let effort = flate2::Compression::new(Self::EFFORT);
        let mut encoder = ZlibEncoder::new(Vec::new(), effort);
        let packing = encoder.write_all(bytes).and_then(|()| encoder.finish());
        packing.unwrap_or(bytes.to_vec())
    }

    fn try_unpack_bytes(
        &self,
        packing: &[u8],
        ceiling: usize,
    ) -> Result<Vec<u8>, CompressionError> {
        let byte_count = packing.len();
        let limit = u64::try_from(ceiling).unwrap_or(u64::MAX).saturating_add(1);
        let mut decoder = ZlibDecoder::new(packing).take(limit);
        let mut bytes = Vec::new();
        if io::copy(&mut decoder, &mut bytes).is_err() || bytes.len() > ceiling {
            return Err(CompressionError::Packing { byte_count });
        }
        Ok(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain_driven_design_application::query::SynchronousQueryHandler;
    use sony_application::archives::Archives;
    use sony_application::archives::adapters::ArchiveAdapters;
    use sony_application::archives::composition::Composition;
    use sony_application::archives::extraction::Extraction;
    use sony_application::archives::inspection::Inspection;
    use sony_application::file::File;
    use sony_application::port::compression::Compression as CompressionPort;
    use sony_application::port::path_digest;

    mod helper {
        use super::*;

        #[derive(Clone, Debug)]
        pub(super) struct PathDigest;

        impl Layer for PathDigest {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for PathDigest {}

        impl Port for PathDigest {}

        impl DrivenPort for PathDigest {}

        impl path_digest::PathDigest for PathDigest {
            fn compute_digest(&self, path: &str) -> [u8; 16] {
                let mut digest = [1; 16];
                for (index, byte) in path.bytes().enumerate() {
                    digest[index % 16] ^= byte;
                }
                digest
            }
        }

        #[derive(Clone, Debug)]
        pub(super) struct Adapters;

        impl Layer for Adapters {
            type Layer = InfrastructureLayer;
        }

        impl ArchiveAdapters for Adapters {
            type PathDigest = PathDigest;
            type Compression = Compression;
        }
    }

    #[test]
    fn bytes_are_packed_and_unpacked_again() {
        let compression = Compression::from(());
        let bytes = [7; 200];

        let packing = compression.pack_bytes(&bytes);

        let bytes_copy = compression.try_unpack_bytes(&packing, 200).unwrap();
        assert_eq!(packing[..2], [0x78, 0xDA]);
        assert!(packing.len() < bytes.len());
        assert_eq!(bytes_copy, bytes);
    }

    #[test]
    fn a_packing_of_more_bytes_than_the_ceiling_is_an_error() {
        let compression = Compression::from(());
        let packing = compression.pack_bytes(&[7; 200]);

        let bytes = compression.try_unpack_bytes(&packing, 199);

        let byte_count = packing.len();
        assert_eq!(bytes.unwrap_err(), CompressionError::Packing { byte_count });
    }

    #[test]
    fn bytes_that_are_no_packing_are_an_error() {
        let compression = Compression::from(());
        let packing = [0x78, 0x9C, 0xFF, 0xFF, 0xFF, 0xFF];

        let bytes = compression.try_unpack_bytes(&packing, usize::MAX);

        let byte_count: usize = 6;
        assert_eq!(bytes.unwrap_err(), CompressionError::Packing { byte_count });
    }

    #[test]
    fn an_archive_of_long_and_of_random_bytes_yields_its_files() {
        let compression = Compression::from(());
        let archives: Archives<helper::Adapters> = Archives::from((
            helper::PathDigest,
            compression,
        ));
        let bytes = (0_u32..65536).map(|index| {
            let bytes = index.wrapping_mul(0x9E3779B1);
            let bytes = (bytes ^ (bytes >> 15)).wrapping_mul(0x85EBCA77);
            bytes.to_be_bytes()[0]
        });
        let files = vec![
            File::from((String::from("one.pak"), vec![7; 200000])),
            File::from((String::from("build/main/two.pak"), bytes.collect())),
            File::from((String::from("three.txt"), b"a short one".to_vec())),
            File::from((String::from("empty.bin"), Vec::new())),
        ];

        let archive = archives
            .resolve_query(Composition::from(files.clone()))
            .unwrap();

        let length = archive.len();
        let contents = archives.resolve_query(Inspection::from(archive)).unwrap();
        let files_copy: Vec<File> = (0..contents.file_count())
            .map(|index| {
                archives
                    .resolve_query(Extraction::from((&contents, index)))
                    .unwrap()
            })
            .collect();
        assert!((65536..67536).contains(&length));
        assert_eq!(files_copy, files);
    }
}
