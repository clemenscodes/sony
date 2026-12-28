# sony_infrastructure_compression_flate2

The compression of zlib, packed with the highest effort. `Compression` fills the driven port `compression::Compression` of
`sony_application` with the crate `flate2`, and `Compression::from(())` makes it.

It belongs to the infrastructure and has the tags `sony` and `infrastructure`. It knows the port and the types
that cross it, and never the core.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_infrastructure_compression_flate2`.

## The book

- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
