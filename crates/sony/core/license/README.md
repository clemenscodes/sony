# sony_core_license

The license a purchase comes with, one file with the ending `rap` of exactly sixteen bytes. Its file
name is the content identifier of the package it belongs to.

`License::try_from(&blob)` reads it, and `Klicensee::from(&license)` computes the sixteen bytes that
open the protected files of that purchase.

It belongs to the layer of the domain and has the tags `sony` and `domain`. It declares no port, reads no
file and has unit tests alone, run by `cargo nextest run --profile debug -p sony_core_license`.

## The book

- [The klicensee](docs/klicensee/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
