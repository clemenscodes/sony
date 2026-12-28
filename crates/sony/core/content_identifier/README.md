# sony_core_content_identifier

The content identifier, which names the content of a purchase. A package, its license and its protected
files state the same one, and it is what pairs them, because the file name of a package means nothing.

`ContentIdentifier` is forty eight bytes, each one a letter of ASCII or zero. It reads as the letters in
front of its first zero.

It belongs to the layer of the domain and has the tags `sony` and `domain`. It is `no_std`, names no foreign crate,
reads no file and declares no port.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_core_content_identifier`.

## The book

- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
