# The ubiquitous language

| Word | What it means |
|---|---|
| Application | The program type of an executable as a disc contains it. |
| Block | Sixteen bytes a cipher decrypts at once. |
| Ceiling | The count of bytes a signed executable needs at least for its header. |
| Cipher | The algorithm that decrypts bytes under a key. |
| Ciphertext | Bytes that are still encrypted. |
| Concatenate Program | To put the headers of the programs behind each other as an executable contains them. |
| Control | The part of a signed executable that states who may start it, its license included. |
| Control End | The offset where the control ends. |
| Decoder | What unpacks the bytes of a section. |
| Decrypt Information | To decrypt the information in front of the metadata with a keyset. |
| Decryptor | What decrypts the blocks of the information. |
| Elf | The format of an executable, whose header states where its programs and its sections begin. |
| Executable | The program the console starts, in the format a disassembler reads. |
| Executable Error | The error of an executable longer than the console can address. |
| Field | One part of a header or a section, big endian, with a fixed count of bytes. |
| Fourth Application | The keyset of an application of the fourth key revision. |
| Fourth Key Revision | The key revision four. |
| Free License | A license for everybody, whose key is the same on every console. |
| Has Packing | Whether the bytes of a section are packed. |
| Has Program | Whether a section belongs to a program and has a key. |
| Header | The first bytes of a signed executable or of its metadata, which state the layout of what follows. |
| Header Error | The error of a header whose magic or length is wrong. |
| Index | The position of a section, a program or a key in its table, counted from zero. |
| Information | The sixty four bytes in front of the metadata, which contain the key and the vector of the metadata. |
| Key | The secret bytes a cipher works with. |
| Key Revision | The generation of keys a signed executable was made with. |
| Keyset | One key and one vector, for one key revision and one program type, and the error of a vault without it. |
| Kind | What a section or an entry of the control contains. |
| Klicensee | The encrypted key of the free license. |
| License | What a signed executable states about who may start it. |
| License Error | The error of a control that ends too early or states a license this crate has no key for. |
| Magic | The four bytes a signed executable or its license begins with. |
| Maybe Key | The key at an index of the metadata or of a license, or nothing where there is none. |
| Maybe Klicensee | The encrypted key of the free license, or nothing where the executable has no license. |
| Maybe Program | The program at an index, or nothing where the header counts fewer. |
| Metadata | The sections of a signed executable and the keys they need, and the error of a keyset that does not decrypt them. |
| Metadata Error | The error of metadata that ends too early or does not decrypt. |
| Npdrm | The program type of an executable with a license, as Sony names it. |
| Packing | The packed form of the bytes of a section, and the error of bytes that do not unpack. |
| Padding | The zero bytes in the information, which show that its keyset is the right one. |
| Program | One part of an executable the console loads into memory, or the type of a program. |
| Read Ciphertext | To select the encrypted bytes of the information or of the metadata. |
| Read License | To read the license from the control. |
| Read Program | To read the offset where the programs begin from the header. |
| Revision | The key revision as a header states it. |
| Section | One part of a signed executable, with its offset, its length and the key it needs. |
| Segment | The encrypted bytes of a section with their key, their vector and the program they belong to. |
| Segment Error | The error of a section that reaches past the end of the file or names a key or a program that does not exist. |
| Select Keyset | To select the one keyset of the vault for a revision and a program type. |
| Signed Blob | The bytes of a signed executable. |
| Sony Core Executable | The crate sony_core_executable, the executable of a console and its signed form. |
| Stream | The cipher of a section, which decrypts a byte at a time. |
| Table | The module of the table of the sections. |
| Twenty Eighth Application | The keyset of an application of the twenty eighth key revision. |
| Twenty Eighth Key Revision | The key revision twenty eight. |
| Twenty Eighth Npdrm | The keyset of an executable with a license of the twenty eighth key revision. |
| Vault | Every keyset this crate knows. |
| Vault Error | The error of a vault without a keyset for a revision and a program type. |
| Vector | The sixteen bytes a cipher begins with, beside its key. |
| Write Section | To copy the table of the sections into the executable. |
| Write Segment | To copy the decrypted bytes of a segment to the offset of its program. |
