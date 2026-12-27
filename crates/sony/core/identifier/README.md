# sony_core_identifier

The identifier a module table contains instead of a name. `Identifier::from(&name)` derives it, and
`Identifier::try_from("32FAAF58")` reads it back.

An identifier is the first four bytes of the SHA-1 digest of the name followed by a suffix of sixteen
bytes, read little endian. Nothing else goes into it, so the same name yields the same identifier
everywhere. The other direction has no computation, because a hash goes one way:
`sony_core_dictionary` looks it up.

`Display` writes eight hexadecimal digits in upper case, and `TryFrom<&str>` accepts exactly that, so
what a report shows is what the next command reads.

It belongs to the layer of the domain and has the tags `sony` and `domain`. It declares no port, reads no
file and has unit tests alone, run by `cargo nextest run --profile debug -p sony_core_identifier`.

## The book

- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
