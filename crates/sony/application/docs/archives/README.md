# The archives

`Archives` handles three queries. `Inspection` reads the table and the manifest of an archive and yields its
`Contents`. `Extraction` unpacks the file at an index of the contents, so a large archive is never
unpacked at once, and an error of one file leaves the others readable. `Composition` packs files into an
archive.

| Error | When |
|---|---|
| `Magic`, `HeaderLength`, `Version`, `Packer`, `RecordLength` | The header is wrong |
| `Length` | The archive ends before a part it names |
| `Manifest`, `FilePath` | The manifest names another count of files, or a line that is no path |
| `Digest`, `FirstBlock` | A record disagrees with the manifest or with the blocks |
| `Block` | A file needs a block the archive does not have |
| `BlockLength` | A block is longer than its part of the file |
| `Packing`, `UnpackedLength` | A block does not unpack, or unpacks to another length than its part of the file |
