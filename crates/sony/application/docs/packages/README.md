# The packages

`Packages` handles two queries. `Inspection` decrypts a package and yields its `Contents`, which are the
content identifier, the count of the entries of the metadata and the files. `Composition` composes a
package from files.

Every record is checked by the inspection, so no file fails afterwards.

| Error | When |
|---|---|
| `Magic`, `HeaderLength`, `Release`, `Platform`, `ContentIdentifier` | The header is wrong |
| `Length` | The package is shorter than its header states |
| `MetadataLength`, `Metadata`, `EntryLength` | The metadata is wrong |
| `RecordKind`, `Name`, `Contents`, `Offset` | A record is wrong |
| `FilePath`, `Letters` | The name of a file is no path under its directory, or no text |
