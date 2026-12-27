# The header

The first 0x80 bytes.

| Offset | Bytes | What it is |
|---|---|---|
| 0x00 | 4 | The magic, `7F504B47` |
| 0x04 | 2 | The release, `8000` for a package of the store |
| 0x06 | 2 | The platform, `0001` for the PlayStation 3 |
| 0x08 | 4 | The offset of the metadata |
| 0x0C | 4 | The count of its entries |
| 0x10 | 4 | The length of the metadata |
| 0x14 | 4 | The count of the records |
| 0x18 | 8 | The length of the package |
| 0x20 | 8 | The offset of the contents |
| 0x28 | 8 | The length of the contents |
| 0x30 | 0x30 | The content identifier |
| 0x60 | 0x10 | A digest |
| 0x70 | 0x10 | The vector of the contents |

A package of another release or of another platform is an error, because its contents are encrypted in
another way. `HeaderError` has the variants `Magic`, `Length`, `Release`, `Platform` and
`ContentIdentifier`.
