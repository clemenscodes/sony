# The ubiquitous language

| Word | What it means |
|---|---|
| Byte | Eight bits, the smallest part of a digest and of a message. |
| Case | Whether a letter is an upper case or a lower case one. The digits of an identifier are in upper case. |
| Checksum | The four bytes a name yields: the first four bytes of the digest of its message, read little endian. |
| Compute Checksum | To read the checksum from the first bytes of a digest. |
| Digest | The bytes SHA-1 yields for the message of a name. |
| Digit | One hexadecimal digit of an identifier, worth four bits of its checksum. |
| First Byte | The byte at the beginning of a digest, the lowest one of its checksum. |
| Fit | Whether a text meets one condition of an identifier. |
| Fourth Byte | The byte of a digest that follows the third one, the highest one of its checksum. |
| Identifier | What a module table contains instead of a name: a checksum of four bytes that follows from the name alone and reads as eight hexadecimal digits in upper case. |
| Identifier Error | The error of a text that is no identifier. |
| Length | The count of bytes of a digest. |
| Message | The bytes a digest is computed from, which are a name and its suffix. |
| Second Byte | The byte of a digest that follows the first one. |
| Sony Core Identifier | The crate sony_core_identifier, the identifier a name yields. |
| Suffix | The sixteen bytes Sony appends to a name before the digest is computed. |
| Third Byte | The byte of a digest that follows the second one. |
