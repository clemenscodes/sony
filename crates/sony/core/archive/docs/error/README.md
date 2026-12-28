# The error

| Error | When |
|---|---|
| `Length` | The archive ends before a part its header or a record names |
| `Block` | A file needs a block the archive does not have |
| `BlockLength` | A block is longer than its part of the file |
| `Digest` | The digest in a record is not the digest of the path in the manifest |
| `FirstBlock` | The offset in a record is not the offset of its first block |
| `Header`, `Manifest` | That part is wrong, with the error of the part |
