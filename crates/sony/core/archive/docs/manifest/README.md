# The manifest

The first record is no file of a game. It is the list of the paths of every other file, one on each line,
in the order of the records, and its digest is sixteen zero bytes. `ManifestError::Manifest` states
that it names another count of files than there are records, and `FilePath` that a line is no path.
