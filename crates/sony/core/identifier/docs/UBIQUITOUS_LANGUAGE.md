# The ubiquitous language

| Word | What it means |
|---|---|
| Case | Whether a letter is an upper case or a lower case one. The digits of an identifier are in upper case. |
| Checksum | The four bytes a name yields: the first four bytes of the digest of its message, read little endian. |
| Digest | The bytes SHA-1 yields for the message of a name. |
| Digit | One hexadecimal digit of an identifier, worth four bits of its checksum. |
| Fit | Whether a text meets one condition of an identifier. |
| Identifier | What a module table contains instead of a name: a checksum of four bytes that follows from the name alone and reads as eight hexadecimal digits in upper case. |
| Identifier Error | The error of a text that is no identifier. |
| Message | The bytes a digest is computed from, which are a name and its suffix. |
| Sony Core Identifier | The crate sony_core_identifier, the identifier a name yields. |
| Suffix | The sixteen bytes Sony appends to a name before the digest is computed. |
