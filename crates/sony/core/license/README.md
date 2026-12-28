# sony_core_license

The license a purchase comes with, one file with the ending `rap` of exactly sixteen bytes. Its file
name is the content identifier of the package it belongs to.

`License::try_from(&blob)` reads it. Decrypted under AES-128 with `License::KEY`, its bytes are the
`Seed`, and `Klicensee::from(&seed)` computes the sixteen bytes that open the protected files of that
purchase.

It belongs to the layer of the domain and has the tags `sony` and `domain`. It is `no_std`, names no foreign crate,
reads no file and declares no port.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_core_license`.

## The book

- [The seed](docs/seed/README.md)
- [The klicensee](docs/klicensee/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
