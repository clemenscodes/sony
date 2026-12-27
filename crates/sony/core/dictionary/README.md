# sony_core_dictionary

Every name this repository knows, under the identifier the name yields.
`Dictionary::try_from(())` reads the names in `assets/names.txt`, and `try_resolve_name(&identifier)`
yields the name of an identifier.

The file contains one name on each line and no identifier. Every identifier is computed from its name
when the dictionary is made, so nothing in the file can state a wrong one: a name nobody exports gets
an identifier no executable contains. A missing name is one more line in the file. The names are those
RPCS3 registers its functions under.

A name that appears twice is one entry. Two different names of one identifier are an error, because
that identifier would no longer mean one function.

It belongs to the layer of the domain and has the tags `sony` and `domain`. It declares no port, reads no
file and has unit tests alone, run by `cargo nextest run --profile debug -p sony_core_dictionary`.

## The book

- [The entry](docs/entry/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
