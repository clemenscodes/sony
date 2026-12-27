# The metadata

A list of entries at the offset the header states. An entry is four bytes of kind, four bytes of length
and that many bytes. The crate reads as many entries as the header counts and yields their count.

The metadata of a package can be longer than its entries. The bytes after the last entry belong to none
and their meaning is unknown.

`MetadataError::Metadata` states that the entries reach past the metadata, `Length` that the package
ends too early, and `Entry` that one entry is wrong.
