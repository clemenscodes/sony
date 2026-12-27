# The metadata

The metadata lists the sections and the keys. A `Section` states its offset, its length, its kind, the
index of its program, whether it is encrypted, the indexes of its key and its vector, and whether it is
packed.

Sixteen bytes in the middle and at the end of the information are zero in every signed executable. Where
they are not, `MetadataError::Metadata` states that the keyset was the wrong one. The same error states
that a section names a key or a program that does not exist.
