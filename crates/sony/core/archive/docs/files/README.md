# The files

`Files` is every file of an archive, and `File` is one path with its bytes. Neither contains an offset or a
length of its own, so no value of them can disagree with itself. An archive is built from them, and
`Files::try_from(&archive)` unpacks all of them at once.
