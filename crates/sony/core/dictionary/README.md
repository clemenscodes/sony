# sony_core_dictionary

Every name this repository knows, under the identifier the name yields.
`Names::try_from(())` reads the names in `assets/names.txt`, `Dictionary::try_from(entries)` puts names
under their identifiers, and `try_resolve_name(&identifier)` yields the name of an identifier.

The file contains one name on each line and no identifier. Whoever makes the dictionary computes every
identifier from its name, so nothing in the file can state a wrong one: a name nobody exports gets an
identifier no executable contains. A missing name is one more line in the file. The names are those
RPCS3 registers its functions under.

A name that appears twice is one entry. Two different names of one identifier are an error, because
that identifier would no longer mean one function.

It belongs to the layer of the domain and has the tags `sony` and `domain`. It is `no_std`, names no foreign crate,
reads no file and declares no port.
It has unit tests alone, run by
`cargo nextest run --profile debug -p sony_core_dictionary`.

## The book

- [The names](docs/names/README.md)
- [The entry](docs/entry/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
