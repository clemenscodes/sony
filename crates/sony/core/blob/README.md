# sony_core_blob

The bytes of a file or of a part of it. `Blob` reads a chunk or a field at an offset, and a read that
reaches past the end is a `BlobError`. `write_chunk` copies bytes to an offset, and the blob grows where
they reach past its end.

It belongs to the layer of the domain and has the tags `sony` and `domain`. It is `no_std`, names no foreign crate,
reads no file and declares no port.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_core_blob`.

## The book

- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
