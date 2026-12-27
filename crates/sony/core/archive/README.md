# sony_core_archive

The archive of a PlayStation game, a file with the ending `psarc` that consists of many files.
`Archive::try_from(&blob)` reads one, `Archive::from(&files)` builds one, and
`Cursor::try_from(&archive)` yields its files one at a time, so a large archive is never unpacked at
once.

An archive is packed with zlib and never encrypted. It has five parts, and every number is big endian.

| Part | Offset | What it is |
|---|---|---|
| Header | 0 | Thirty two bytes that state the layout |
| Records | 32 | One record of thirty bytes for every file |
| Lengths of the blocks | after the records | Two bytes for every block |
| Blocks | the length of the table in the header | The packed bytes of every file |
| Remnant | after the last block | Bytes no record names |

The header, the records and the lengths of the blocks are the table of the archive. An archive that was
read goes back out byte for byte, and that includes the remnant. An archive built from files has none.

It belongs to the layer of the domain and has the tags `sony` and `domain`. It declares no port, reads no
file and has unit tests alone, run by `cargo nextest run --profile debug -p sony_core_archive`.

## The book

- [The header](docs/header/README.md)
- [The record](docs/record/README.md)
- [The block](docs/block/README.md)
- [The manifest](docs/manifest/README.md)
- [The files](docs/files/README.md)
- [The file path](docs/file_path/README.md)
- [The cursor](docs/cursor/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
