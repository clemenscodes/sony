# The metadata

The metadata lists the sections and the keys, encrypted with AES-128-CTR. It has only the sections that
belong to a program and have a key, because the others are copied as they are.

`MetadataError::Length` states that the file ends inside the metadata, and `Metadata` that the keyset
was the wrong one or that a section names a key or a program that does not exist.
