# The signed executable

A container with the executable inside it, encrypted in sections.

| Part | What it is |
|---|---|
| Header | The offsets of every other part, the key revision and the program type |
| Control | Who may start the executable, its license included |
| Metadata | The sections, with their keys and their vectors |
| Sections | The parts of the executable, encrypted and in part packed |

The decryption reads them in this order, and every step needs the one before it:

1. The header, and with it the key revision and the program type.
2. The license in the control.
3. The keyset of the vault for that key revision and that program type.
4. The information, the 64 bytes in front of the metadata. Under a free license it is decrypted with
   AES-128-CBC and the klicensee first, and always with AES-256-CBC and the keyset. It contains the
   key and the vector of the metadata.
5. The metadata, with AES-128-CTR.
6. Every encrypted section of a program, with AES-128-CTR and the key and the vector its metadata names,
   and then unpacked with zlib where the section states it is packed.

The ELF header, the program headers and the section headers are copied as they are. Every section goes to
the offset its program header states. An executable grows where a part reaches past the length the header
states.

| Error | When |
|---|---|
| `Length` | The file ends before an offset or a length inside it |
| `Packing` | A packed section does not unpack |
| `Header`, `License`, `Vault`, `Metadata` | That part is wrong, with the error of the part |
