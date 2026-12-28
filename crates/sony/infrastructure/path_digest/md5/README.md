# sony_infrastructure_path_digest_md5

The path digest MD5. `PathDigest` fills the driven port `path_digest::PathDigest` of
`sony_application` with the crate `md-5`, and `PathDigest::from(())` makes it.

It belongs to the infrastructure and has the tags `sony` and `infrastructure`. It knows the port and the types
that cross it, and never the core.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_infrastructure_path_digest_md5`.

## The book

- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
