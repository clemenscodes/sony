# The ubiquitous language

| Word | What it means |
|---|---|
| Archive | The module and the error of the archives. |
| Archive Adapter | The type that names the adapters the archives work with. |
| Archives | The application service that reads and composes archives. |
| Authentication Code | The driven port that computes the authentication code of a message under a key. |
| Block Cipher | The driven port that decrypts one block on its own. |
| Catalog | The application service that derives the identifier of a name and resolves the name of an identifier. |
| Catalog Error | The error of a catalog: a text is no name or no identifier, or the dictionary has no name for it. |
| Chain Cipher | The driven port that decrypts blocks that are chained to each other. |
| Chain Key | The key of a chain of blocks, of sixteen or of thirty two bytes. |
| Chunk | Some bytes of a file that follow each other. |
| Compose Dictionary | To derive the identifier of every name and compose the dictionary from them. |
| Compose Entry | To pack the bytes of a file into the blocks of an entry. |
| Composition | The query for the bytes of an archive or a package that contains the files of a list. |
| Compression | The driven port that packs bytes and unpacks them again. |
| Compression Error | The error of bytes that do not unpack. |
| Compute Code | To compute the authentication code of a message under a key. |
| Compute Digest | To compute the digest of a message or of a path. |
| Content | What a protected file states about the content it belongs to. |
| Contents | What an inspection found in an archive or a package, which its files are taken from. |
| Decrypt Block | To decrypt one block, or the blocks of a chain, under a key. |
| Decrypt Metadata | To decrypt the metadata of a signed executable under the key of its information. |
| Decrypt Segment | To decrypt a segment and unpack it where it is packed. |
| Decryption | The query for the executable inside a signed one. |
| Derivation | The query for the identifier of a name. |
| Derive Identifier | To compute the identifier of a name. |
| Executable | The module and the error of the executables. |
| Executable Adapter | The type that names the adapters the executables work with. |
| Executables | The application service that decrypts signed executables. |
| Extraction | The query for one file of an archive. |
| Function | A function a module exports, with its name and the identifier the name yields. |
| Inspection | The query for the contents of an archive or a package. |
| License Adapter | The type that names the adapters the licenses work with. |
| Licenses | The application service that derives a klicensee from a license and verifies a protected file with it. |
| Message Digest | The driven port that computes the SHA-1 digest of a message. |
| Message Digest Type | The type of the adapter that fills the port of the message digest. |
| Pack Byte | To pack bytes, so that they need less room. |
| Packages | The application service that reads and composes packages. |
| Path Digest | The driven port that computes the MD5 digest of a path. |
| Port | The module of the driven ports of this crate. |
| Remnant | The part of a file that is not unpacked yet. |
| Resolution | The query for the name of an identifier. |
| Sixteen Byte | The length of a key of AES-128. |
| Sony Application | The crate sony_application, the use cases of sony. |
| Stream Cipher | The driven port that encrypts and decrypts bytes with the stream a key and a vector yield. |
| Stream Cipher Type | The type of the adapter that fills the port of the stream cipher. |
| Thirty Two Byte | The length of a key of AES-256. |
| Transform Byte | To combine bytes with the stream of a cipher, which encrypts and decrypts alike. |
| Unpack Block | To restore the bytes of a block where they are packed. |
| Unpack Byte | To restore packed bytes, up to a ceiling. |
| Unpack Record | To restore the bytes of a record from its blocks. |
| Verification | The query for the content of a protected file, which its klicensee has to open. |
