# sony_infrastructure_chain_cipher_cbc

The chain of AES blocks in the mode CBC, with a key of 128 or of 256 bits. `ChainCipher` fills the driven port `chain_cipher::ChainCipher` of
`sony_application` with the crate `cbc`, and `ChainCipher::from(())` makes it.

It belongs to the infrastructure and has the tags `sony` and `infrastructure`. It knows the port and the types
that cross it, and never the core.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_infrastructure_chain_cipher_cbc`.

## The book

- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
