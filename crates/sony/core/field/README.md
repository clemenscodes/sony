# sony_core_field

One part of a file with a fixed count of bytes, big endian. `Field::from(&bytes)` reads one and fills it
with zeroes in front where the bytes are fewer, and a field converts from and into the integers of Rust.

It belongs to the layer of the domain and has the tags `sony` and `domain`. It is `no_std`, names no foreign crate,
reads no file and declares no port.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_core_field`.

## The book

- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
