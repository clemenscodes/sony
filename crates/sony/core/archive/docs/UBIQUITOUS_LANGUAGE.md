# The ubiquitous language

| Word | What it means |
|---|---|
| Archive | One file that consists of many files, in packed blocks and without encryption. |
| Archive Error | The error of an archive that is broken in one of its parts. |
| Backslash | The character \, which separates no steps of a file path. |
| Block | One part of a file in an archive, packed on its own. |
| Block End | The offset where a block ends. |
| Block Range | The offsets where a block begins and ends. |
| Ceiling | The smallest value a field of a certain length has no room for. |
| Check Format | To compare the version and the packer of a header with those this crate reads. |
| Compute Field Length | To compute how many bytes a field needs for a block length. |
| Contents | The part of an archive that follows its table, which is its blocks. |
| Decoder | What unpacks the bytes of a block. |
| Digest | The sixteen bytes MD5 yields for a file path, which a record contains instead of the path. |
| Disc | The disc of a game, whose archives state the minor version three. |
| Disc Root | The root of a disc, which no file path begins with. |
| Effort | How much work the encoder puts into the packing of a block. |
| Encoder | What packs the bytes of a block. |
| End | The offset where a part ends. |
| Entry | One file as an archive stores it: the digest of its path, its length and its blocks. |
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
| Index | The position of a record, a block or a path in its table, counted from zero. |
| Letter | One character of a path. |
| Line | One line of a manifest, which contains one file path. |
| Magic | The four bytes an archive begins with. |
| Major Version | The first half of a version, which is one in every archive. |
| Manifest | The first record of an archive, which lists the path of every other file, one on each line. |
| Manifest Error | The error of a manifest that disagrees with the records or contains a line that is no path. |
| Minor Version | The second half of a version, three on a disc and four in the store. |
| Packer | The four letters of the algorithm that packed the blocks. |
| Packing | The packed form of the bytes of a block, and the error of bytes that do not unpack. |
| Padding | The zero bytes in front of a field that is shorter than a number of Rust. |
| Path | The path of a file in an archive. |
| Read Block | To select the bytes of the block at an index. |
| Read Field | To decode one field of the lengths of the blocks. |
| Read Manifest | To read the manifest from its bytes and compare its count of paths with the records. |
| Read Manifest Record | To select the first record, whose digest is zero, because it has no path. |
| Read Offset | To add up the lengths of the blocks to the offsets where they begin. |
| Read Record | To select the record at an index. |
| Record | What an archive states for one file: the digest of its path, its first block, its length and its offset. |
| Select Path | To select the path of the record at an index. |
| Select Record | To select the record at an index and compare it with a path and its digest. |
| Separator | The slash between two steps of a file path. |
| Sony Core Archive | The crate sony_core_archive, the archive of a PlayStation game. |
| Table | The part in front of the blocks: the header, the records and the lengths of the blocks. |
| Text | The characters of a manifest. |
| Unpack Block | To restore the bytes of a block from their packing. |
| Unpacked Length | The count of bytes of a file a block contains, before it is packed. |
| Version | The version of the format of an archive, a major and a minor one. |
| Zlib | The one algorithm that packs the archives this crate reads. |
