# The catalog

`Catalog::from(message_digest)` handles two queries, and both yield a `Function`, the name of a function
and the identifier that name yields. `Derivation` is the query for the identifier of a name. It needs no
entry of the dictionary, because an identifier follows from its name alone. `Resolution` is the query for
the name of an identifier, eight hexadecimal digits in upper case.

| Error | When |
|---|---|
| `Name` | A text is no name |
| `Identifier` | The text of a resolution is no identifier |
| `Absence` | No name of the dictionary yields the identifier |
| `Collision`, `Vacancy` | The dictionary has two names for one identifier, or none at all |
