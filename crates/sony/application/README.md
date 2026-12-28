# sony_application

The use cases of sony. It is the only crate that names the core: the adapters, the presentations and
every other project see the types of the application alone.

| Service | What it does |
|---|---|
| `archives::Archives` | Reads the files of an archive one at a time and composes an archive from files |
| `packages::Packages` | Reads the files of a package and composes a package from files |
| `licenses::Licenses` | Derives a klicensee from a license and verifies a protected file with it |
| `executables::Executables` | Decrypts a signed executable |
| `catalog::Catalog` | Derives the identifier of a name and resolves the name of an identifier |

Every service is made of its adapters and resolves its queries through `SynchronousQueryHandler`:

```rust
let archives: Archives<Adapters> = Archives::from((path_digest, compression));
let contents = archives.resolve_query(Inspection::from(bytes))?;
let file = archives.resolve_query(Extraction::from((&contents, 0)))?;
```

Whoever composes a service that needs several adapters names them in a type of its own that implements
`ArchiveAdapters`, `LicenseAdapters` or `ExecutableAdapters`. Every error contains the values the file
states, in types of Rust.

It belongs to the layer of the application and has the tags `sony` and `application`. It declares the driven
ports of the ciphers, the digests and the compression, which the crates under
`crates/sony/infrastructure` fill, and its tests fill them with simple ones of their own.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_application`.

## The book

- [The ports](docs/port/README.md)
- [The file](docs/file/README.md)
- [The archives](docs/archives/README.md)
- [The packages](docs/packages/README.md)
- [The licenses](docs/licenses/README.md)
- [The executables](docs/executables/README.md)
- [The catalog](docs/catalog/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
