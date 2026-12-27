# sony_core_package

The package, one file with the ending `pkg` that the store sells with everything of a purchase in it.
`Package::try_from(&blob)` opens one, `Package::from(files)` builds one, and `Cursor::from(&package)`
yields its files one after the other.

A package is a header, metadata and contents. Only the contents are encrypted, under AES-128 in counter
mode. The counter begins with the vector in the header and counts up by one for every sixteen bytes. The
key is the same for every package of the store, `PKG_AES_KEY` in RPCS3.

A package has no checksum, so the table of its records is the only evidence that the key was right.
Every record is therefore checked when the package is opened, and no file can fail afterwards. A package
this crate builds has a vector of zeroes, and reading it back yields the files it was built from.

It belongs to the layer of the domain and has the tags `sony` and `domain`. It declares no port, reads no
file and has unit tests alone, run by `cargo nextest run --profile debug -p sony_core_package`.

## The book

- [The header](docs/header/README.md)
- [The metadata](docs/metadata/README.md)
- [The record](docs/record/README.md)
- [The file](docs/file/README.md)
- [The cursor](docs/cursor/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
