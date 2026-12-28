# sony_core_name

The name of a function in the module that exports it. `Name` accepts letters, digits and underscores
and nothing else, and the case is part of the name.

It belongs to the layer of the domain and has the tags `sony` and `domain`. It is `no_std`, names no foreign crate,
reads no file and declares no port.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_core_name`.

## The book

- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
