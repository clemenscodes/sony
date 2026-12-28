# The ciphertext

`Ciphertext` is a package whose contents are still encrypted. It has the vector of the contents and their
bytes, and its header and its metadata were checked.

| Error | When |
|---|---|
| `Length` | The package is shorter than its header states |
| `Header`, `Metadata` | That part is wrong, with the error of the part |
