mod error;

pub mod adapters;
pub mod decryption;

pub use error::ExecutableError;

use crate::executables::adapters::ExecutableAdapters;
use crate::executables::decryption::Decryption;
use crate::port::block_cipher::BlockCipher;
use crate::port::chain_cipher::{ChainCipher, ChainKey};
use crate::port::compression::Compression;
use crate::port::stream_cipher::StreamCipher;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use domain_driven_design_application::query::{Query, SynchronousQueryHandler};
use sony_core_blob::Blob;
use sony_core_executable::Executable;
use sony_core_executable::elf::Elf;
use sony_core_executable::elf::table::SectionTable;
use sony_core_executable::header::Header;
use sony_core_executable::information::Information;
use sony_core_executable::license::License;
use sony_core_executable::metadata::Metadata;
use sony_core_executable::segment::Segment;
use sony_core_executable::vault::Vault;

#[derive(Clone, Debug)]
pub struct Executables<Adapters: ExecutableAdapters> {
    block_cipher: Adapters::BlockCipher,
    chain_cipher: Adapters::ChainCipher,
    stream_cipher: Adapters::StreamCipher,
    compression: Adapters::Compression,
}

impl<Adapters: ExecutableAdapters> Layer for Executables<Adapters> {
    type Layer = ApplicationLayer;
}

impl<Adapters: ExecutableAdapters> ApplicationService for Executables<Adapters> {}

impl<Adapters: ExecutableAdapters> Executables<Adapters> {
    const VECTOR: [u8; 16] = [0; 16];

    fn try_decrypt_information(
        &self,
        signed_blob: &Blob,
        header: &Header,
    ) -> Result<Information, ExecutableError> {
        let license = License::try_from((signed_blob, header))?;
        let vault = Vault::from(());
        let keyset = vault.try_select_keyset(header)?;
        let mut blocks = Information::try_read_ciphertext(signed_blob, header)?;
        if let Some(klicensee) = license.maybe_klicensee() {
            let license_key = self.block_cipher.decrypt_block(&License::KEY, klicensee);
            let key = ChainKey::from(license_key);
            blocks = self
                .chain_cipher
                .decrypt_blocks(&key, &Self::VECTOR, blocks);
        }
        let key = ChainKey::from(*keyset.key());
        let blocks = self
            .chain_cipher
            .decrypt_blocks(&key, keyset.vector(), blocks);
        Information::try_from(blocks).map_err(ExecutableError::from)
    }

    fn try_decrypt_metadata(
        &self,
        signed_blob: &Blob,
        header: &Header,
    ) -> Result<Metadata, ExecutableError> {
        let information = self.try_decrypt_information(signed_blob, header)?;
        let ciphertext = Metadata::try_read_ciphertext(signed_blob, header)?;
        let key = information.key();
        let vector = information.vector();
        let headers = self.stream_cipher.transform_bytes(key, vector, ciphertext);
        let headers = Blob::from(headers);
        let metadata = Metadata::try_from((&headers, signed_blob.length()));
        metadata.map_err(ExecutableError::from)
    }

    fn try_decrypt_segment(&self, segment: &Segment) -> Result<Vec<u8>, ExecutableError> {
        let ciphertext = segment.ciphertext();
        let key = segment.key();
        let vector = segment.vector();
        let bytes = self.stream_cipher.transform_bytes(key, vector, ciphertext);
        if !segment.has_packing() {
            return Ok(bytes);
        }
        let bytes = self.compression.try_unpack_bytes(&bytes, usize::MAX);
        bytes.map_err(ExecutableError::from)
    }
}

impl<Adapters: ExecutableAdapters>
    From<(
        Adapters::BlockCipher,
        Adapters::ChainCipher,
        Adapters::StreamCipher,
        Adapters::Compression,
    )> for Executables<Adapters>
{
    fn from(
        (block_cipher, chain_cipher, stream_cipher, compression): (
            Adapters::BlockCipher,
            Adapters::ChainCipher,
            Adapters::StreamCipher,
            Adapters::Compression,
        ),
    ) -> Self {
        Self {
            block_cipher,
            chain_cipher,
            stream_cipher,
            compression,
        }
    }
}

impl<Adapters: ExecutableAdapters> SynchronousQueryHandler<Decryption> for Executables<Adapters> {
    fn resolve_query(&self, decryption: Decryption) -> <Decryption as Query>::Output {
        let signed_blob = Blob::from(Vec::from(decryption));
        let header = Header::try_from(&signed_blob)?;
        let metadata = self.try_decrypt_metadata(&signed_blob, &header)?;
        let elf = Elf::try_from((&signed_blob, &header))?;
        let mut executable = Executable::try_from((&header, &elf))?;
        for section in metadata.sections() {
            let segment = Segment::try_from((&signed_blob, &metadata, &elf, section))?;
            let bytes = self.try_decrypt_segment(&segment)?;
            executable = executable.try_write_segment(&segment, &bytes)?;
        }
        let section_table = SectionTable::try_from((&signed_blob, &header, &elf))?;
        let executable = executable.try_write_sections(&section_table)?;
        Ok(Vec::from(executable))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::executables::adapters::tests::helper::Adapters;
    use crate::port::{block_cipher, chain_cipher, compression, stream_cipher};

    mod fixture {
        use super::*;

        pub(super) fn executables_factory() -> Executables<Adapters> {
            let block_cipher = block_cipher::tests::helper::BlockCipher;
            let chain_cipher = chain_cipher::tests::helper::ChainCipher;
            let stream_cipher = stream_cipher::tests::helper::StreamCipher;
            let compression = compression::tests::helper::Compression;
            Executables::from((block_cipher, chain_cipher, stream_cipher, compression))
        }

        pub(super) fn signed_blob_factory() -> Blob {
            Blob::from(vec![0; 0x400])
                .write_chunk(0x000, b"SCE\0")
                .write_chunk(0x008, &[0, 1])
                .write_chunk(0x00C, &[0, 0, 1, 0])
                .write_chunk(0x016, &[1, 0xD0])
                .write_chunk(0x01E, &[2, 0])
                .write_chunk(0x036, &[2, 0])
                .write_chunk(0x03E, &[2, 0x40])
                .write_chunk(0x046, &[3, 0x80])
                .write_chunk(0x07C, &[0, 0, 0, 8])
                .write_chunk(0x227, &[0x40])
                .write_chunk(0x22F, &[0xC0])
                .write_chunk(0x238, &[0, 1, 0, 0x10, 0, 2])
                .write_chunk(0x24F, &[0x80])
                .write_chunk(0x267, &[0x20])
                .write_chunk(0x380, &[0x5A])
        }

        pub(super) fn headers_factory() -> Blob {
            Blob::from(vec![0; 0x70])
                .write_chunk(0x0C, &[0, 0, 0, 1, 0, 0, 0, 2])
                .write_chunk(0x26, &[3, 0])
                .write_chunk(0x2F, &[0x20])
                .write_chunk(0x33, &[2])
                .write_chunk(0x43, &[3])
                .write_chunk(0x4B, &[1])
                .write_chunk(0x50, &[0x33; 0x10])
                .write_chunk(0x60, &[0x44; 0x10])
        }
    }

    mod helper {
        use super::*;

        pub(super) fn executable_factory(
            signed_blob: Blob,
            headers: &Blob,
            section: &[u8],
        ) -> Vec<u8> {
            let executables = fixture::executables_factory();
            let header = Header::try_from(&signed_blob).unwrap();
            let vault = Vault::from(());
            let keyset = vault.try_select_keyset(&header).unwrap();
            let key = ChainKey::from(*keyset.key());
            let blocks = [[1; 16], [0; 16], [2; 16], [0; 16]];
            let chain_cipher = &executables.chain_cipher;
            let information = chain_cipher.decrypt_blocks(&key, keyset.vector(), blocks);
            let stream_cipher = &executables.stream_cipher;
            let headers = stream_cipher.transform_bytes(&[1; 16], &[2; 16], headers.bytes());
            let section = stream_cipher.transform_bytes(&[0x33; 16], &[0x44; 16], section);
            let blob = signed_blob
                .write_chunk(0x120, information.as_flattened())
                .write_chunk(0x160, &headers)
                .write_chunk(0x300, &section);
            Vec::from(blob)
        }
    }

    #[test]
    fn a_segment_is_decrypted_to_the_offset_of_its_program() {
        let executables = fixture::executables_factory();
        let signed_blob = fixture::signed_blob_factory();
        let headers = fixture::headers_factory();
        let bytes = helper::executable_factory(signed_blob, &headers, &[0xAB; 0x20]);

        let executable = executables.resolve_query(Decryption::from(bytes)).unwrap();

        assert_eq!(executable.len(), 0x200);
        assert_eq!(&executable[0x80..0xA0], &[0xAB; 0x20]);
        assert_eq!(executable[0xA0], 0);
        assert_eq!(executable[0xC0], 0x5A);
    }

    #[test]
    fn a_packed_segment_is_unpacked() {
        let executables = fixture::executables_factory();
        let signed_blob = fixture::signed_blob_factory();
        let headers = fixture::headers_factory()
            .write_chunk(0x2F, &[10])
            .write_chunk(0x4F, &[2]);
        let section = executables.compression.pack_bytes(&[0xCD; 0x20]);
        let bytes = helper::executable_factory(signed_blob, &headers, &section);

        let executable = executables.resolve_query(Decryption::from(bytes)).unwrap();

        assert_eq!(&executable[0x80..0xA0], &[0xCD; 0x20]);
    }

    #[test]
    fn a_packed_segment_that_does_not_unpack_is_an_error() {
        let executables = fixture::executables_factory();
        let signed_blob = fixture::signed_blob_factory();
        let headers = fixture::headers_factory().write_chunk(0x4F, &[2]);
        let bytes = helper::executable_factory(signed_blob, &headers, &[0; 0x20]);

        let executable = executables.resolve_query(Decryption::from(bytes));

        let byte_count: usize = 0x20;
        assert_eq!(
            executable.unwrap_err(),
            ExecutableError::Packing { byte_count }
        );
    }

    #[test]
    fn the_key_of_a_free_license_decrypts_the_information_as_well() {
        let executables = fixture::executables_factory();
        let signed_blob = fixture::signed_blob_factory()
            .write_chunk(0x5F, &[0x80])
            .write_chunk(0x67, &[0x30])
            .write_chunk(0x80, &[0, 0, 0, 3, 0, 0, 0, 0x30])
            .write_chunk(0x90, b"NPD\0")
            .write_chunk(0x9B, &[3]);
        let headers = fixture::headers_factory();
        let bytes = helper::executable_factory(signed_blob, &headers, &[0xAB; 0x20]);

        let executable = executables.resolve_query(Decryption::from(bytes));

        assert_eq!(executable.unwrap_err(), ExecutableError::Metadata);
    }

    #[test]
    fn every_broken_step_of_a_decryption_is_an_error() {
        let executables = fixture::executables_factory();
        let signed_blob = fixture::signed_blob_factory();
        let headers = fixture::headers_factory();
        let bytes = helper::executable_factory(signed_blob, &headers, &[0xAB; 0x20]);
        let changes = [
            (0x000, b"PSAR"),
            (0x064, &[0, 0, 0, 0x10]),
            (0x07C, &[0, 0, 0, 9]),
            (0x00C, &[0, 0, 3, 0xF0]),
            (0x014, &[0, 0, 1, 0]),
            (0x034, &[0, 0, 3, 0xF0]),
            (0x044, &[0, 0, 3, 0xF0]),
        ];

        let outcomes = changes.map(|(offset, chunk)| {
            let mut bytes = bytes.clone();
            bytes[offset..offset + 4].copy_from_slice(chunk);
            executables.resolve_query(Decryption::from(bytes))
        });

        let byte_count: usize = 0x400;
        let magic = b"PSAR".to_vec();
        let keyset = ExecutableError::Keyset {
            revision: 1,
            program: 9,
        };
        let errors = [
            Err(ExecutableError::Magic { magic }),
            Err(ExecutableError::LicenseLength { byte_count }),
            Err(keyset),
            Err(ExecutableError::MetadataLength { byte_count }),
            Err(ExecutableError::MetadataLength { byte_count }),
            Err(ExecutableError::Length { byte_count }),
            Err(ExecutableError::Length { byte_count }),
        ];
        assert_eq!(outcomes, errors);
    }

    #[test]
    fn an_offset_past_the_ceiling_of_an_executable_is_an_error() {
        let executables = fixture::executables_factory();
        let headers = fixture::headers_factory();
        let offsets: [usize; 3] = [0x018, 0x228, 0x248];

        let outcomes = offsets.map(|offset| {
            let signed_blob = fixture::signed_blob_factory().write_chunk(offset, &[0xFF; 8]);
            let bytes = helper::executable_factory(signed_blob, &headers, &[0xAB; 0x20]);
            executables.resolve_query(Decryption::from(bytes))
        });

        let length = usize::MAX;
        let error = ExecutableError::Ceiling { length };
        assert_eq!(
            outcomes,
            [Err(error.clone()), Err(error.clone()), Err(error)]
        );
    }

    #[test]
    fn a_section_that_names_an_absent_key_is_an_error() {
        let executables = fixture::executables_factory();
        let signed_blob = fixture::signed_blob_factory();
        let headers = fixture::headers_factory().write_chunk(0x47, &[5]);
        let bytes = helper::executable_factory(signed_blob, &headers, &[0xAB; 0x20]);

        let executable = executables.resolve_query(Decryption::from(bytes));

        assert_eq!(executable.unwrap_err(), ExecutableError::Metadata);
    }

    #[test]
    fn a_free_license_encrypts_the_information_a_second_time() {
        let executables = fixture::executables_factory();
        let signed_blob = fixture::signed_blob_factory()
            .write_chunk(0x5F, &[0x80])
            .write_chunk(0x67, &[0x30])
            .write_chunk(0x80, &[0, 0, 0, 3, 0, 0, 0, 0x30])
            .write_chunk(0x90, b"NPD\0")
            .write_chunk(0x9B, &[3]);
        let header = Header::try_from(&signed_blob).unwrap();
        let headers = fixture::headers_factory();
        let bytes = helper::executable_factory(signed_blob, &headers, &[0xAB; 0x20]);
        let klicensee = License::FreeLicense.maybe_klicensee().unwrap();
        let block_cipher = &executables.block_cipher;
        let key = ChainKey::from(block_cipher.decrypt_block(&License::KEY, klicensee));
        let blob = Blob::from(bytes);
        let blocks = Information::try_read_ciphertext(&blob, &header).unwrap();
        let chain_cipher = &executables.chain_cipher;
        let blocks = chain_cipher.decrypt_blocks(&key, &[0; 16], blocks);
        let bytes = Vec::from(blob.write_chunk(0x120, blocks.as_flattened()));

        let executable = executables.resolve_query(Decryption::from(bytes)).unwrap();

        assert_eq!(executable.len(), 0x200);
        assert_eq!(&executable[0x80..0xA0], &[0xAB; 0x20]);
    }
    #[test]
    fn an_executable_without_a_section_is_its_elf_its_programs_and_its_table() {
        let executables = fixture::executables_factory();
        let signed_blob = fixture::signed_blob_factory();
        let headers = fixture::headers_factory().write_chunk(0x0C, &[0; 8]);
        let bytes = helper::executable_factory(signed_blob.clone(), &headers, &[0xAB; 0x20]);

        let executable = executables.resolve_query(Decryption::from(bytes)).unwrap();

        assert_eq!(executable.len(), 0x200);
        assert_eq!(executable[..0x40], signed_blob.bytes()[0x200..0x240]);
        assert_eq!(executable[0x40..0x78], signed_blob.bytes()[0x240..0x278]);
        assert_eq!(executable[0x80..0xA0], [0; 0x20]);
        assert_eq!(executable[0xC0], 0x5A);
    }
}
