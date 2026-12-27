# The ubiquitous language

| Word | What it means |
|---|---|
| Application | The program type of an executable as a disc contains it. |
| Block | Sixteen bytes a cipher decrypts at once. |
| Ceiling | The count of bytes a signed executable needs at least for its header. |
| Cipher | The algorithm that decrypts bytes under a key. |
| Control | The part of a signed executable that states who may start it, its license included. |
| Control End | The offset where the control ends. |
| Decoder | What unpacks the bytes of a section. |
| Decrypt Executable | To decrypt a signed executable into the executable inside it. |
| Decrypt Information | To decrypt the information in front of the metadata with a keyset. |
| Decryptor | What decrypts the blocks of the information. |
| Elf | The format of an executable, whose header states where its programs and its sections begin. |
| Executable | The program the console starts, in the format a disassembler reads. |
| Extended Header | The second part of the header, which states the program type. |
| Field | One part of a header or a section, big endian, with a fixed count of bytes. |
| Fourth Application | The keyset of an application of the fourth key revision. |
| Fourth Key Revision | The key revision four. |
| Free License | A license for everybody, whose key is the same on every console. |
| Has Key | Whether the bytes of a section are encrypted under a key. |
| Has Packing | Whether the bytes of a section are packed. |
| Header | The first bytes of a signed executable or of its metadata, which state the layout of what follows. |
| Header Error | The error of a header whose magic or length is wrong. |
| Information | The sixty four bytes in front of the metadata, which contain the key and the vector of the metadata. |
| Is Program | Whether a section belongs to a program. |
| Key | The secret bytes a cipher works with. |
| Key Revision | The generation of keys a signed executable was made with. |
| Keyset | One key and one vector, for one key revision and one program type, and the error of a vault without it. |
| Kind | What a section or an entry of the control contains. |
| Klicensee | The encrypted key of the free license. |
| License | What a signed executable states about who may start it. |
| License Error | The error of a control that ends too early or states a license this crate has no key for. |
| Magic | The four bytes a signed executable or its license begins with. |
| Maybe Key | The key at an index of the metadata or of a license, or nothing where there is none. |
| Metadata | The sections of a signed executable and the keys they need, and the error of a keyset that does not decrypt them. |
| Metadata Error | The error of metadata that ends too early or does not decrypt. |
| Npdrm | The program type of an executable with a license, as Sony names it. |
| Packing | The packed form of the bytes of a section, and the error of bytes that do not unpack. |
| Padding | The zero bytes in the information, which show that its keyset is the right one. |
| Program | One part of an executable the console loads into memory, or the type of a program. |
| Read Program | To copy the program headers out of a signed executable. |
| Revision | The key revision as a header states it. |
| Section | One part of a signed executable, with its offset, its length and the key it needs. |
| Select Keyset | To select the one keyset of the vault for a revision and a program type. |
| Signed Byte | One byte of a signed executable. |
| Signed Executable | An executable as Sony ships it, signed and encrypted. |
| Signed Executable Error | The error of a signed executable that is broken in one of its parts. |
| Sony Core Executable | The crate sony_core_executable, the executable of a console and its signed form. |
| Stream | The cipher of a section, which decrypts a byte at a time. |
| Twenty Eighth Application | The keyset of an application of the twenty eighth key revision. |
| Twenty Eighth Key Revision | The key revision twenty eight. |
| Twenty Eighth Npdrm | The keyset of an executable with a license of the twenty eighth key revision. |
| Vault | Every keyset this crate knows. |
| Vault Error | The error of a vault without a keyset for a revision and a program type. |
| Vector | The sixteen bytes a cipher begins with, beside its key. |
| Word | A field of eight bytes. |
| Write Section | To copy the section headers of a signed executable into the executable. |
