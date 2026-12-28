# sony_infrastructure_message_digest_sha1

The message digest SHA-1. `MessageDigest` fills the driven port `message_digest::MessageDigest` of
`sony_application` with the crate `sha1`, and `MessageDigest::from(())` makes it.

It belongs to the infrastructure and has the tags `sony` and `infrastructure`. It knows the port and the types
that cross it, and never the core.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_infrastructure_message_digest_sha1`.

## The book

- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
