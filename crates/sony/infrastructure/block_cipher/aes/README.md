# sony_infrastructure_block_cipher_aes

The block cipher AES-128. `BlockCipher` fills the driven port `block_cipher::BlockCipher` of
`sony_application` with the crate `aes`, and `BlockCipher::from(())` makes it.

It belongs to the infrastructure and has the tags `sony` and `infrastructure`. It knows the port and the types
that cross it, and never the core.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_infrastructure_block_cipher_aes`.

## The book

- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
