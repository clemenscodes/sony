# sony_application

The use cases of sony. `catalog::Catalog` is the application service, and it resolves two queries:
`derivation::Derivation` is the query for the identifier of a name, and `resolution::Resolution` the one for the name of
an identifier. Both yield a `function::Function` in the language of the application, so no presentation
names a crate of the core.

It belongs to the layer of the application and has the tags `sony` and `application`. It declares no port,
because the names are compiled into the program. It has unit tests alone, run by `cargo nextest run --profile debug -p sony_application`.

## The book

- [The catalog](docs/catalog/README.md)
- [The derivation](docs/derivation/README.md)
- [The resolution](docs/resolution/README.md)
- [The function](docs/function/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
