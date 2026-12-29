# sony

The formats Sony decided for the PlayStation 3, as crates of Rust: the archive of a game, the package of a
purchase with its license and its protected files, the signed executable, and the identifier a module
exports a function under. Every byte is read and written here, and no file is opened: a caller hands in
the bytes.

## Using it

```toml
[workspace.dependencies]
domain_driven_design_application = { git = "https://github.com/clemenscodes/ddd" }
sony_application = { git = "https://github.com/clemenscodes/sony", tag = "v0.0.12" }
sony_infrastructure_compression_flate2 = { git = "https://github.com/clemenscodes/sony", tag = "v0.0.12" }
sony_infrastructure_path_digest_md5 = { git = "https://github.com/clemenscodes/sony", tag = "v0.0.12" }
```

[`sony_application`](crates/sony/application/README.md) is the interface of the library: a project hands
bytes to its services and gets files, klicensees and executables back. The core is private to it. The
ciphers, the digests and the compression are ports, and a project composes each service with the adapters
it needs:

| Service | What it reads | Adapters |
|---|---|---|
| `archives` | The archive of a game, `psarc` | `path_digest_md5`, `compression_flate2` |
| `packages` | The package of a purchase, `pkg` | `stream_cipher_ctr` |
| `licenses` | The license of a purchase, `rap`, and its protected file, `edat` | `block_cipher_aes`, `authentication_code_cmac` |
| `executables` | The signed executable, `EBOOT.BIN` | `block_cipher_aes`, `chain_cipher_cbc`, `stream_cipher_ctr`, `compression_flate2` |
| `catalog` | The names and the identifiers of functions | `message_digest_sha1` |

Every adapter is a crate whose name begins with `sony_infrastructure_`.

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
