# The ubiquitous language

| Word | What it means |
|---|---|
| Backslash | The character \, which separates no steps of a file path. |
| Ceiling | The offset where a part of a package ends. |
| Check Record | To compare the offsets and the lengths of a record with the contents of its package. |
| Console | The PlayStation 3, the one platform whose packages this crate reads. |
| Contents | The encrypted part of a package: its table, the names of its files and the files. |
| Cursor | A package together with the index of its next file, which yields one file after the other. |
| Decrypt Contents | To decrypt the contents of a package under the key every package shares. |
| Digest | The sixteen bytes in a header that follow the content identifier. |
| Directory | The kind of a record that names a directory and no file. |
| Disc Root | The root of a disc, which no file path begins with. |
| Entry | One part of the metadata of a package: a kind, a length and that many bytes. |
| Entry Error | The error of an entry that reaches past the metadata. |
| Field | One part of a header or a record, big endian, with a fixed count of bytes. |
| File | One file of a package: its path and its bytes. |
| File Path | The path of a file from the root of a package. |
| File Path Error | The error of a name that is no path under the installation directory. |
| Header | The first bytes of a package, which state where every other part begins. |
| Header Error | The error of a header whose magic, length, release, platform or content identifier is wrong. |
| Is Directory | Whether a record names a directory. |
| Key | The sixteen bytes every package of the store is encrypted with. |
| Kind | What a record names, a directory or a file. |
| Kind Error | The error of a kind no package of this repository states. |
| Magic | The four bytes a package begins with. |
| Maybe File | The file of a record at an index, or nothing where that record names a directory. |
| Metadata | The entries that follow the header of a package. |
| Metadata Error | The error of metadata that ends too early or whose entries reach past its end. |
| Name | The letters of a file path as the contents of a package state them. |
| Package | One encrypted file of the store with everything of a purchase in it. |
| Package Error | The error of a package that is broken in one of its parts. |
| Padding | The four bytes at the end of a record that no field of it uses. |
| Parent | The step of a path that leads out of a directory. |
| Path | The path of a file in a package. |
| Platform | The console a package was made for. |
| Platform Error | The error of a platform other than the PlayStation 3. |
| Read Record | To decode the records at the front of the contents. |
| Record | One row of the table of a package: where a name and a file begin, how long they are, and their kind. |
| Record Error | The error of a record whose kind is wrong. |
| Release | Where a package comes from, the store or the studio. |
| Release Error | The error of a package that never came from the store. |
| Separator | The slash between two steps of a file path. |
| Sony Core Package | The crate sony_core_package, the package of a purchase. |
| Stream | The cipher of the contents, which decrypts a byte at a time. |
| Table | The records at the front of the contents. |
| Vector | The sixteen bytes a stream begins with, beside its key. |
| Word | A field of eight bytes. |
