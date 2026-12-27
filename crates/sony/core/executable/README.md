# sony_core_executable

The executable of a console and its signed form. `SignedExecutable::from(blob)` is the file as Sony ships
it, such as `EBOOT.BIN`, and `try_decrypt_executable()` yields the `Executable` inside it, an ELF file a
disassembler reads.

It belongs to the layer of the domain and has the tags `sony` and `domain`. It declares no port, reads no
file and has unit tests alone, run by `cargo nextest run --profile debug -p sony_core_executable`.

## The book

- [The signed executable](docs/signed_executable/README.md)
- [The header](docs/signed_executable/header/README.md)
- [The license](docs/signed_executable/license/README.md)
- [The metadata](docs/signed_executable/metadata/README.md)
- [The vault](docs/signed_executable/vault/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
