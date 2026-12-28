# The executables

`Executables` handles the query `Decryption`, which yields the bytes of the executable inside a signed
one. Every step needs the one before it:

1. The header, and with it the key revision and the program type.
2. The license in the control.
3. The keyset of the vault for that key revision and that program type.
4. The information, decrypted with the klicensee under a free license, and always with the keyset.
5. The metadata, decrypted with the key and the vector of the information.
6. Every encrypted section of a program, decrypted with its own key and vector, and unpacked where the
   metadata states that it is packed.

| Error | When |
|---|---|
| `Magic`, `HeaderLength` | The file is no signed executable or ends inside its header |
| `LicenseLength`, `License` | The control is broken, or the license needs a key of one console |
| `Keyset` | The vault has no keyset for the revision and the program type |
| `MetadataLength`, `Metadata` | The metadata ends too early or did not decrypt |
| `Length` | The file ends before an offset or a length inside it |
| `Packing` | A packed section does not unpack |
| `Ceiling` | The executable is longer than the console can address |
