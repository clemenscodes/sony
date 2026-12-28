# sony_presentation_command_line

The command line of sony. It prints the identifier of a name and the name of an identifier.

```
cargo run -p sony_presentation_command_line -- name hash cellHttpUtilParseUri
[SONY] cellHttpUtilParseUri yields 32FAAF58.

cargo run -p sony_presentation_command_line -- identifier resolve 9647570B
[SONY] 9647570B is the identifier of sendto.
```

It belongs to the layer of the presentation and has the tags `sony` and `presentation`. It depends on
`sony_application`, composes its catalog with `sony_infrastructure_message_digest_sha1` and names no
crate of the core. It has unit tests alone, run by `cargo nextest run --profile debug -p sony_presentation_command_line`.

## The book

- [The arguments](docs/arguments/README.md)
- [The arguments of a name](docs/arguments/name/README.md)
- [The arguments of an identifier](docs/arguments/identifier/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
