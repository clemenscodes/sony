# The header

| Offset | Bytes | What it is |
|---|---|---|
| 0x00 | 4 | The magic, `PSAR` |
| 0x04 | 2 | The major version, 1 |
| 0x06 | 2 | The minor version, 3 on a disc and 4 in the store |
| 0x08 | 4 | The packer, `zlib` |
| 0x0C | 4 | The length of the table, where the blocks begin |
| 0x10 | 4 | The length of a record, 30 |
| 0x14 | 4 | The count of the records |
| 0x18 | 4 | The length of an unpacked block, 65536 |
| 0x1C | 4 | The flags, zero |

An archive of a version other than 1.3 and 1.4, one packed with another algorithm than `zlib` and one with
records shorter than thirty bytes are errors with their measured value: `Version`, `Packer` and
`RecordLength`. `Magic` contains the first bytes of a file that is no archive, and `Length` the length
of a file that ends inside its header.
