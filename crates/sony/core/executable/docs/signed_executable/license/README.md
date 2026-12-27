# The license

The control is a list of entries, each with four bytes of kind and four bytes of length. The entry of the
kind 3 contains the license. It begins with `NPD\0`, and eight bytes further it states the type of the
license.

The type 3 is the free license, whose key is the same on every console. An executable without this entry
has no license, which is the case for an application. `LicenseError::License` contains any other type,
because its key belongs to one console, and `Length` states that the control is broken.
