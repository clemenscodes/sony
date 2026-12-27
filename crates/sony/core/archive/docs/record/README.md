# The record

| Offset | Bytes | What it is |
|---|---|---|
| 0x00 | 16 | The MD5 digest of the file path |
| 0x10 | 4 | The index of the first block of the file |
| 0x14 | 5 | The length of the unpacked file |
| 0x19 | 5 | The offset of the first block in the archive |

Five bytes suffice for an archive that is longer than four bytes can state. The digest covers every
letter of the path, from the root of the archive to the ending of the file.
