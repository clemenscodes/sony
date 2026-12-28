# sony_infrastructure_stream_cipher_ctr

The stream of AES-128 in the mode CTR, whose counter has 128 bits and is big endian. `StreamCipher` fills the driven port `stream_cipher::StreamCipher` of
`sony_application` with the crate `ctr`, and `StreamCipher::from(())` makes it.

It belongs to the infrastructure and has the tags `sony` and `infrastructure`. It knows the port and the types
that cross it, and never the core.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_infrastructure_stream_cipher_ctr`.

## The book

- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
