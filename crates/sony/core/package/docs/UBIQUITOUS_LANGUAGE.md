# The ubiquitous language

| Word | What it means |
|---|---|
| Backslash | The character \, which separates no steps of a file path. |
| Ceiling | The offset where a part of a package ends. |
| Check Format | To compare the magic, the release and the platform of a header with those this crate reads. |
| Ciphertext | A package whose contents are still encrypted. |
| Ciphertext Error | The error of a package whose header, length or metadata is wrong, before its contents are decrypted. |
| Compose Blob | To put the encrypted contents behind the header of a package. |
| Contents | The encrypted part of a package: its table, the names of its files and the files. |
| Contents End | The offset where the contents of a package end. |
| Digest | The sixteen bytes in a header that follow the content identifier. |
| Directory | The kind of a record that names a directory and no file. |
| Disc Root | The root of a disc, which no file path begins with. |
| Entry | One part of the metadata of a package: a kind, a length and that many bytes. |
| Extract File | To copy the files out of the contents, one after the other. |
| Field | One part of a header or a record, big endian, with a fixed count of bytes. |
| File | One file of a package: its path and its bytes. |
| File End | The offset where a file ends. |
| File Path | The path of a file from the root of a package. |
| File Path Error | The error of a name that is no path under the installation directory. |
| Header | The first bytes of a package, which state where every other part begins. |
| Header Error | The error of a header whose magic, length, release, platform or content identifier is wrong. |
| Is Directory | Whether a record names a directory. |
| Key | The sixteen bytes every package of the store is encrypted with. |
| Kind | What a record names, a directory or a file. |
| Letter | One character of a file path, and the error of a name that is no text. |
| Magic | The four bytes a package begins with. |
| Maybe Path | The path of the file a record names, or nothing where it names a directory. |
| Metadata | The entries that follow the header of a package. |
| Metadata Error | The error of metadata that ends too early or whose entries reach past its end. |
| Name | The letters of a file path as the contents of a package state them. |
| Package | One encrypted file of the store with everything of a purchase in it. |
| Package Error | The error of a package that is broken in one of its parts. |
| Padding | The four bytes at the end of a record that no field of it uses. |
| Parent | The step of a path that leads out of a directory. |
| Path | The path of a file in a package. |
| Platform | The console a package was made for. |
| Read Contents | To read the bytes a record names from the contents. |
| Read Entry End | To read the offset where an entry of the metadata ends. |
| Read Record | To read the records at the front of the contents. |
| Record | One row of the table of a package: where a name and a file begin, how long they are, and their kind. |
| Record Error | The error of a record whose kind is wrong. |
| Release | Where a package comes from, the store or the studio. |
| Separator | The slash between two steps of a file path. |
| Sony Core Package | The crate sony_core_package, the package of a purchase. |
| Stream | The cipher of the contents, which decrypts a byte at a time. |
| Table | The records at the front of the contents. |
| Vector | The sixteen bytes a stream begins with, beside its key. |
| Write Path | To add the path the contents state for the name of a record. |
