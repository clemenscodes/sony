# The record

One row of the table at the front of the contents, 0x20 bytes long. Every offset counts from the front of
the contents.

| Offset | Bytes | What it is |
|---|---|---|
| 0x00 | 4 | The offset of the name |
| 0x04 | 4 | The length of the name |
| 0x08 | 8 | The offset of the file |
| 0x10 | 8 | The length of the file |
| 0x18 | 4 | The kind, with flags in the bytes in front of it |
| 0x1C | 4 | Padding of zeroes |

The kind 4 is a directory, and 1, 2, 3 and 9 are files. Another kind is a `RecordError::Kind`.
