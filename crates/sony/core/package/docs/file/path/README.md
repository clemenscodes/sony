# The path of a file

`FilePath` is the path of a file from the root of the package. A path is an error where it is empty,
begins with a slash, contains a backslash or contains the step `..`, so no file of a package can be
written outside the directory it is installed in. `FilePathError::Letters` states that a name is no
text.
