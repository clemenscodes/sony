# The ubiquitous language

| Word | What it means |
|---|---|
| Archive | One file that consists of many files, in packed blocks and without encryption. |
| Archive Error | The error of an archive that is broken in one of its parts. |
| Backslash | The character \, which separates no steps of a file path. |
| Block | One part of a file in an archive, packed on its own. |
| Block Error | The error of a block that does not unpack. |
| Ceiling | The smallest value a field of a certain length has no room for. |
| Compose Manifest | To list the paths of files as a manifest. |
| Compute Field Length | To compute how many bytes a field needs for a block length. |
| Contents | The part of an archive that follows its table, which is its blocks. |
| Cursor | An archive, its manifest and the index of its next file, which yields one file after the other. |
| Cursor Error | The error of an archive whose records disagree with its manifest or its blocks. |
| Decoder | What unpacks the bytes of a block. |
| Digest | The sixteen bytes MD5 yields for a file path, which a record contains instead of the path. |
| Disc | The disc of a game, whose archives state the minor version three. |
| Disc Root | The root of a disc, which no file path begins with. |
| Effort | How much work the encoder puts into the packing of a block. |
| Encoder | What packs the bytes of a block. |
| End | The offset where a part ends. |
| Field | One part of a header or a record, big endian, with a fixed count of bytes. |
| File | One file of an archive: its path and its bytes. |
| File Path | The path of a file from the root of an archive. |
| File Path Error | The error of a line that is no path from the root of an archive. |
| First Block | The index of the block a file begins at, and the error of a record that states a wrong offset for it. |
| Fit | Whether a version is one this crate reads. |
| Flag | One bit of the last four bytes of a header, which are zero in every archive of this repository. |
| Has Packing | Whether the bytes of a block are packed. |
| Header | The first thirty two bytes of an archive, which state its layout. |
| Header Error | The error of a header whose magic, length, version or packer is wrong. |
| Line | One line of a manifest, which contains one file path. |
| Magic | The four bytes an archive begins with. |
| Major Version | The first half of a version, which is one in every archive. |
| Manifest | The first record of an archive, which lists the path of every other file, one on each line. |
| Manifest Error | The error of a manifest that disagrees with the records or contains a line that is no path. |
| Maybe File | The file at a path, or nothing where no file has that path. |
| Maybe Offset | The offset of a block, or nothing where the archive has no such block. |
| Maybe Path | The path of a record at an index, or nothing where the manifest names none. |
| Minor Version | The second half of a version, three on a disc and four in the store. |
| Packer | The four letters of the algorithm that packed the blocks. |
| Packer Error | The error of a packer other than zlib. |
| Packing | The packed form of the bytes of a block, and the error of bytes that do not unpack. |
| Padding | The zero bytes in front of a field that is shorter than a number of Rust. |
| Path | The path of a file in an archive. |
| Read Field | To decode one field of the lengths of the blocks. |
| Read File | To compare one record with the manifest and the blocks and unpack its file. |
| Read Record | To select the record at an index. |
| Record | What an archive states for one file: the digest of its path, its first block, its length and its offset. |
| Remnant | The bytes after the last block of an archive, which no record names. |
| Separator | The slash between two steps of a file path. |
| Sony Core Archive | The crate sony_core_archive, the archive of a PlayStation game. |
| Stream | The first byte of a stream of zlib, which marks a packed block. |
| Table | The part in front of the blocks: the header, the records and the lengths of the blocks. |
| Unpack Block | To restore the bytes of a block from their packing. |
| Unpack File | To restore a file from its blocks. |
| Version | The version of the format of an archive, a major and a minor one. |
| Version Error | The error of a version this crate does not read. |
| Zlib | The one algorithm that packs the archives this crate reads. |
