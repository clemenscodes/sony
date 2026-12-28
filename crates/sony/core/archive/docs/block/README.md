# The block

A file is cut into pieces of 65536 bytes, and every piece is packed on its own. The count of the blocks
follows from the length of the table.

```
blocks = (length of the table - 32 - records * 30) / 2
```

A length of zero means 65536 bytes, the one length that needs more than two bytes. A piece that
packing would not make shorter is stored as it is.

So the length of a block shows whether it is packed. A block as long as its part of the file is stored as
it is, whatever its first bytes are, and a shorter one is packed. The part of the file is 65536 bytes, or
what remains of the file for its last block. A block longer than that is an error.

`Block::from((chunk, packing))` is the shorter one of a piece and its packing.
