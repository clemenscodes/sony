# The header

| Offset | What it is |
|---|---|
| 0x00 | The magic, `SCE\0` |
| 0x08 | The key revision |
| 0x0C | The offset of the information, less 0x20 |
| 0x10 | The offset where the metadata ends |
| 0x18 | The length of the executable |
| 0x30 | The offset of the ELF header |
| 0x38 | The offset of the program headers |
| 0x40 | The offset of the section headers |
| 0x58 | The offset of the control |
| 0x60 | The length of the control |
| 0x7C | The program type |

`HeaderError::SignedExecutable` contains the magic of a file that is no signed executable, and `Length`
the length of a file that ends inside its header.
