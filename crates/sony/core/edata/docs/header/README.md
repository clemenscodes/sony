# The header

The first 0x100 bytes. A file with other values is an error, because no file of another kind was ever
measured.

| Offset | Bytes | What it is | What the crate accepts |
|---|---|---|---|
| 0x00 | 4 | The magic | `4E504400`, which is `NPD\0` |
| 0x04 | 4 | The version | 2 |
| 0x08 | 4 | The kind of the license | 2, a license file |
| 0x10 | 0x30 | The content identifier | Letters and zeroes |
| 0x80 | 4 | The flags | 12 |
| 0x84 | 4 | The length of a block | Any |
| 0x88 | 8 | The length of the content | Any |
| 0xA0 | 0x10 | The hash of the 0xA0 bytes in front of it | What the klicensee yields |

`HeaderError` has one variant for every part that is wrong: `Magic`, `Length`, `Version`, `License`,
`Flags` and `ContentIdentifier`.
