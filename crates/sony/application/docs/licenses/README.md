# The licenses

`Licenses` handles two queries. `Derivation` yields the `Klicensee` of a license, and
`LicenseError::Length` states that a file is not sixteen bytes long. `Verification` compares a protected
file with a klicensee and yields its `Content`: the content identifier, the length of a block and the
length of the content.

| Error | When |
|---|---|
| `Magic`, `Length`, `Version`, `License`, `Flags`, `ContentIdentifier` | The header of the protected file is wrong |
| `Klicensee` | The klicensee does not open the file |
