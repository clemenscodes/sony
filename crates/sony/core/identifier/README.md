# sony_core_identifier

The identifier a module table contains instead of a name. `Identifier::from(&digest)` reads it from the
SHA-1 digest of a `Message`, and `Identifier::try_from("32FAAF58")` reads it from its digits.

An identifier is the first four bytes of the SHA-1 digest of the name followed by a suffix of sixteen
bytes, read little endian. Nothing else goes into it, so the same name yields the same identifier
everywhere. The other direction has no computation, because a hash goes one way:
`sony_core_dictionary` looks it up.

`Display` writes eight hexadecimal digits in upper case, and `TryFrom<&str>` accepts exactly that, so
what a report shows is what the next command reads.

It belongs to the layer of the domain and has the tags `sony` and `domain`. It is `no_std`, names no foreign crate,
reads no file and declares no port.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_core_identifier`.

## The book

- [The message](docs/message/README.md)
- [The digest](docs/digest/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
