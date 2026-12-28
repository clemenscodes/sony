# The block

A file is cut into pieces of 65536 bytes, and every piece is packed on its own. The count of the blocks
follows from the length of the table.

```
blocks = (length of the table - 32 - records * 30) / 2
```

A length of zero means 65536 bytes, the one length that needs more than two bytes. Whether a block is
packed shows its first byte, `78` for a stream of zlib. A piece that packing would make longer is stored
as it is.

`Block::from((chunk, packing))` is the shorter one of a piece and its packing.
