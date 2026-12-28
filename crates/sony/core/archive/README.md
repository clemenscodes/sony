# sony_core_archive

The archive of a PlayStation game, a file with the ending `psarc` that consists of many files.
`Archive::try_from(blob)` reads the table of one,
and `Archive::from(entries)` composes one. The archive selects a record and the bytes of a block, and
the blocks stay packed: whoever calls the crate unpacks them and computes the digests of the paths.

An archive is packed with zlib and never encrypted. It has five parts, and every number is big endian.

| Part | Offset | What it is |
|---|---|---|
| Header | 0 | Thirty two bytes that state the layout |
| Records | 32 | One record of thirty bytes for every file |
| Lengths of the blocks | after the records | Two bytes for every block |
| Blocks | the length of the table in the header | The packed bytes of every file |
| Rest | after the last block | Bytes no record names |

The header, the records and the lengths of the blocks are the table of the archive. An archive that was
read goes back out byte for byte, and that includes the bytes after the last block. An archive composed from entries has
none.

It belongs to the layer of the domain and has the tags `sony` and `domain`. It is `no_std`, names no foreign crate,
reads no file and declares no port.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_core_archive`.

## The book

- [The header](docs/header/README.md)
- [The record](docs/record/README.md)
- [The digest of a record](docs/record/digest/README.md)
- [The block](docs/block/README.md)
- [The entry](docs/entry/README.md)
- [The manifest](docs/manifest/README.md)
- [The file path](docs/file_path/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
