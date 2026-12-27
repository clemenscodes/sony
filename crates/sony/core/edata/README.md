# sony_core_edata

The protected file of a package, with the ending `edat`, which only a license opens.
`Edata::try_from((&blob, &klicensee))` reads one and verifies its hash, so a value of `Edata` is always a
file its klicensee opens.

The hash is an AES-CMAC of the 0xA0 bytes in front of it. Its key is the klicensee, decrypted under
AES-128 with the key RPCS3 names `EDAT_KEY_0`. Where the hash of the file differs, the license belongs
to another file.

A protected file of a package states a length of zero: it has no content of its own. A program reads it
to learn whether the console may use the content of the purchase, so this crate decrypts no block.

It belongs to the layer of the domain and has the tags `sony` and `domain`. It declares no port, reads no
file and has unit tests alone, run by `cargo nextest run --profile debug -p sony_core_edata`.

## The book

- [The header](docs/header/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
