# The cursor

`Cursor` reads the manifest when it is made and then unpacks one file for every step. For each file it
compares the digest of the path with the digest in the record, and the offset in the record with the
offset the lengths of the blocks yield.

| Error | When |
|---|---|
| `Digest` | The digest in a record is not the digest of the path in the manifest |
| `FirstBlock` | The offset in a record is not the offset of its first block |
| `Archive`, `Manifest` | That part is wrong, with the error of the part |
