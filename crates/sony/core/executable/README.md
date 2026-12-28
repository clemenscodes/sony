# sony_core_executable

The signed executable of a console, such as `EBOOT.BIN`, and the executable inside it, an ELF file a
disassembler reads. The crate reads every part of the signed file and states which bytes are encrypted
and under which key and vector. Whoever calls it decrypts them and hands the text back.

| Part | What it is |
|---|---|
| Header | The offsets of every other part, the key revision and the program type |
| Control | Who may start the executable, its license included |
| Metadata | The sections, with their keys and their vectors |
| Sections | The parts of the executable, encrypted and in part packed |

`Executable::try_from((&header, &elf))` begins an executable as its ELF header and its program headers.
Every segment then goes to the offset its program states, and the section headers follow at the end. An
executable grows where a part reaches past the length the header states, up to the 4294967295 bytes the
console can address.

It belongs to the layer of the domain and has the tags `sony` and `domain`. It is `no_std`, names no foreign crate,
reads no file and declares no port.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_core_executable`.

## The book

- [The header](docs/header/README.md)
- [The license](docs/license/README.md)
- [The vault](docs/vault/README.md)
- [The keyset](docs/vault/keyset/README.md)
- [The information](docs/information/README.md)
- [The metadata](docs/metadata/README.md)
- [The segment](docs/segment/README.md)
- [The ELF header](docs/elf/README.md)
- [The table of the sections](docs/elf/table/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
