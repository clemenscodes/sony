# sony

The formats Sony decided for the PlayStation 3, as crates of Rust: the archive of a game, the package of a
purchase with its license and its protected files, the signed executable, and the identifier a module
exports a function under. Every byte is read and written here, and no file is opened: a caller hands in
the bytes.

## Using it

```toml
[workspace.dependencies]
bytes = { git = "https://github.com/clemenscodes/bytes", tag = "v0.0.3" }
sony_core_archive = { git = "https://github.com/clemenscodes/sony", tag = "v0.0.7" }
```

Every format is a crate of its own, and a project depends on the ones it reads.

| Crate | What it reads |
|---|---|
| [`sony_core_archive`](crates/sony/core/archive/README.md) | The archive of a game, `psarc` |
| [`sony_core_package`](crates/sony/core/package/README.md) | The package of a purchase, `pkg` |
| [`sony_core_license`](crates/sony/core/license/README.md) | The license of a purchase, `rap` |
| [`sony_core_edata`](crates/sony/core/edata/README.md) | The protected file of a purchase, `edat` |
| [`sony_core_executable`](crates/sony/core/executable/README.md) | The signed executable, `EBOOT.BIN` |
| [`sony_core_content_identifier`](crates/sony/core/content_identifier/README.md) | The name of the content of a purchase |
| [`sony_core_name`](crates/sony/core/name/README.md) | The name of a function |
| [`sony_core_identifier`](crates/sony/core/identifier/README.md) | The identifier a name yields |
| [`sony_core_dictionary`](crates/sony/core/dictionary/README.md) | The names of identifiers |

[`sony_presentation_command_line`](crates/sony/presentation/command_line/README.md) is the program that
derives and resolves identifiers.

## Working on it

```
nix develop
cargo nextest run --profile debug
moon ci --downstream deep --include-relations
```

The last command is the gate of the tree. `CLAUDE.md` and the files directly in `docs` state the rules:
`STYLE.md`, `ARCHITECTURE.md`, `GATES.md`, `TOOLCHAIN.md`, `OUTPUTS.md` and `ROADMAP.md`.
