# The ubiquitous language

| Word | What it means |
|---|---|
| Blob | The bytes of a file or of a part of it, which its fields and its chunks are read from. |
| Blob Error | The error of a read that reaches past the end of a blob. |
| Chunk End | The offset where a chunk ends. |
| Count | How many of something there are. |
| Offset | The count of bytes in front of a part of a file. |
| Read Chunk | To read the bytes of a certain length at an offset. |
| Read Field | To read the field at an offset. |
| Sony Core Blob | The crate sony_core_blob, the bytes of a file. |
| Write Chunk | To copy bytes to an offset of a blob, which grows where they reach past its end. |
