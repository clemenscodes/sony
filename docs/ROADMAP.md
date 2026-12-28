# Roadmap

This document states the finished product and nothing else: no history, no progress and no dates.

## Goal

Sony is the library for every format Sony decided for the PlayStation 3. Tools such as xbreak read and
write the files of a game with it, without an emulator. It is finished when no tool decodes one of these
formats with code of its own.

## Requirements

- An archive and a package are read and built, and an archive that was read goes back out byte for byte.
- A signed executable is decrypted into the file a disassembler reads.
- A license yields its klicensee, and a protected file shows whether that klicensee opens it.
- A name yields its identifier, and the dictionary yields the name of an identifier.
- Only what can be derived or measured is part of the product. A number somebody assigned, such as the
  number of a system call, is not.
- A file with a value no file ever showed is an error with that value, and never a guess.
- The library opens no file, knows no disc and has no unsafe code.
- The product ships for `x86_64-unknown-linux-gnu`.

## Approach

One family of crates, `sony`. The core has one crate for every format and knows its rules alone. The
application has the use cases of every format and declares the ciphers, the digests and the compression as
ports, the infrastructure has one adapter for each of them, and the presentation has the command line.
