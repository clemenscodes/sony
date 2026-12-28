# sony_infrastructure_authentication_code_cmac

The authentication code of AES-CMAC. `AuthenticationCode` fills the driven port `authentication_code::AuthenticationCode` of
`sony_application` with the crate `cmac`, and `AuthenticationCode::from(())` makes it.

It belongs to the infrastructure and has the tags `sony` and `infrastructure`. It knows the port and the types
that cross it, and never the core.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_infrastructure_authentication_code_cmac`.

## The book

- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
