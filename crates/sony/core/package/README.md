# sony_core_package

The package, one file with the ending `pkg` that the store sells with everything of a purchase in it.
`Ciphertext::try_from(blob)` reads the parts of one that are not encrypted, and
`Package::try_from((&ciphertext, contents))` reads its files from the decrypted contents.
`Package::from(files)` composes one, and `compose_blob` puts its encrypted contents behind the header.

A package is a header, metadata and contents. Only the contents are encrypted, under AES-128 in counter
mode. The counter begins with the vector in the header and counts up by one for every sixteen bytes. The
key is the same for every package of the store, `PKG_AES_KEY` in RPCS3.

A package has no checksum, so the table of its records is the only evidence that the key was right.
Every record is therefore checked when the package is opened, and no file can fail afterwards. A package
this crate builds has a vector of zeroes, and reading it back yields the files it was built from.

It belongs to the layer of the domain and has the tags `sony` and `domain`. It is `no_std`, names no foreign crate,
reads no file and declares no port.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_core_package`.

## The book

- [The ciphertext](docs/ciphertext/README.md)
- [The header](docs/header/README.md)
- [The metadata](docs/metadata/README.md)
- [The record](docs/record/README.md)
- [The file](docs/file/README.md)
- [The path of a file](docs/file/path/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
